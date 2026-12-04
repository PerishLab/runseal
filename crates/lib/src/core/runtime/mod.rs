use std::ffi::OsString;

use anyhow::{Context, Result, bail};

use crate::core::{
    config::Config,
    injections,
    profile::{self, Profile},
    symbol,
};
use crate::tool;

#[path = "runner.rs"]
mod runner;

pub struct Outcome {
    pub code: Option<i32>,
}

pub struct Execution<'a> {
    config: &'a Config,
    profile: Profile,
    command: Command,
    handoff: Vec<(OsString, Option<OsString>)>,
}

pub fn run(config: &Config) -> Result<Outcome> {
    Execution::prepare(config)?.run()
}

impl<'a> Execution<'a> {
    pub fn prepare(config: &'a Config) -> Result<Self> {
        let profile = Profile::load(config)?;
        let command = Command::resolve(&config.command, &profile)?;
        Ok(Self {
            config,
            profile,
            command,
            handoff: Vec::new(),
        })
    }

    pub fn handoff(&mut self, entries: impl IntoIterator<Item = (OsString, Option<OsString>)>) {
        self.handoff.extend(entries);
    }

    pub fn argv(&self) -> Option<&[String]> {
        match &self.command {
            Command::External(argv) => Some(argv),
            Command::Tool(_, _) => None,
        }
    }

    pub fn variable(&self, name: &str) -> Option<&str> {
        self.profile.env.vars.get(name).map(String::as_str)
    }

    pub fn run(self) -> Result<Outcome> {
        injections::Lifecycle::with(&self.profile, |env| match &self.command {
            Command::External(argv) => {
                let code = runner::Runner::run(self.config, argv, env, &self.handoff)?;
                Ok(Outcome { code: Some(code) })
            }
            Command::Tool(name, argv) => {
                let _ = env;
                tool::run(name, argv, &self.profile.env.vars)?;
                Ok(Outcome { code: Some(0) })
            }
        })
    }
}

pub fn inspect(config: &Config) -> Result<()> {
    let profile = Profile::load(config)?;
    crate::parse::emit(&format!("RUNSEAL_HOME={}", config.home.display()))?;
    crate::parse::emit(&format!("RUNSEAL_PROFILE={}", config.label()))?;
    crate::parse::emit(&format!("RUNSEAL_ROOT={}", config.root.display()))?;
    if let Some(path) = &config.path {
        crate::parse::emit(&format!("RUNSEAL_PROFILE_PATH={}", path.display()))?;
    }
    crate::parse::emit(&format!("RUNSEAL_ENV={}", profile.env.vars.len()))?;
    crate::parse::emit(&format!("RUNSEAL_ARGV={}", profile.argv.len()))?;
    crate::parse::emit(&format!("RUNSEAL_SYMLINK={}", profile.symlink.len()))?;
    Ok(())
}

pub fn resolve(config: &Config, uris: &[String]) -> Result<()> {
    for uri in uris {
        crate::parse::emit(&profile::resolve(&config.root, uri)?.display().to_string())?;
    }
    Ok(())
}

enum Command {
    External(Vec<String>),
    Tool(String, Vec<String>),
}

impl Command {
    fn resolve(command: &[String], profile: &Profile) -> Result<Self> {
        if command.is_empty() {
            bail!("profile mode requires a command or @tool");
        }
        let argv = Rewrite::apply(command, profile)?;
        let Some(name) = argv[0].strip_prefix('@') else {
            return Ok(Self::External(argv));
        };
        if name.is_empty() {
            bail!("@tool name must not be empty");
        }
        symbol::valid(name).with_context(|| format!("invalid @tool name: @{name}"))?;
        Ok(Self::Tool(name.to_string(), argv[1..].to_vec()))
    }
}

struct Rewrite;

impl Rewrite {
    fn apply(command: &[String], profile: &Profile) -> Result<Vec<String>> {
        let Some(injected) = profile.argv.get(&command[0]) else {
            return Ok(command.to_vec());
        };
        if injected.is_empty() {
            bail!("argv injection for {} must not be empty", command[0]);
        }
        let mut rewritten = Vec::with_capacity(command.len() + injected.len());
        rewritten.push(command[0].clone());
        rewritten.extend(injected.iter().cloned());
        rewritten.extend(command[1..].iter().cloned());
        Ok(rewritten)
    }
}
