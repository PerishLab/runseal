use super::{Deed, Input};
use crate::github::{Cause, Client, Error, Outcome};
use crate::parse;
use anyhow::Result;
use clap::{Parser, error::ErrorKind};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) fn run(argv: &[String], vars: &BTreeMap<String, String>) -> Result<()> {
    let input = match Input::try_parse_from(
        std::iter::once("@github").chain(argv.iter().map(String::as_str)),
    ) {
        Ok(input) => input,
        Err(error) if error.kind() == ErrorKind::DisplayHelp => {
            return parse::write(&error.to_string());
        }
        Err(error) => return Err(error.into()),
    };
    let json = input.json;
    let comment = matches!(&input.deed, Deed::Comment { .. });
    match execute(input, vars) {
        Ok(value) if comment && !json => parse::emit(&receipt(&value)),
        Ok(value) => display(json, &value),
        Err(error) => {
            if json {
                parse::emit(&parse::dump("error", &serde_json::to_value(&error)?)?)?;
            }
            if comment && !json && error.outcome == Outcome::Unknown {
                anyhow::bail!("{error}. Read back the original Issue before submitting again.");
            }
            Err(error.into())
        }
    }
}

fn receipt(value: &Value) -> String {
    const ACCEPTED: &str = "GitHub comment accepted";
    let Some(url) = value["value"]["url"].as_str().filter(|url| {
        url.starts_with("https://github.com/") && url.bytes().all(|byte| byte.is_ascii_graphic())
    }) else {
        return ACCEPTED.to_string();
    };
    let line = format!("{ACCEPTED} · {url}");
    let summary = value["value"]["body"].as_str().and_then(signature);
    match summary {
        Some(summary) => format!("{line}\n{summary}"),
        None => line,
    }
}

fn signature(body: &str) -> Option<String> {
    let (_, tail) = body.rsplit_once("\n\n<!-- concord.issue-comment/v2\n")?;
    let data = tail.strip_suffix("\n-->")?;
    if data.len() > 4096 || data.contains('\n') {
        return None;
    }
    let value: Value = serde_json::from_str(data).ok()?;
    let summary = value["summary"].as_str()?;
    let details = summary.strip_prefix("Concord ")?;
    let safe = !details.is_empty()
        && summary.len() <= 1024
        && details.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(
                    character,
                    ' ' | '-' | '_' | '.' | '+' | ':' | '/' | '·' | '…'
                )
        });
    safe.then(|| summary.to_string())
}

fn display(json: bool, value: &Value) -> Result<()> {
    if json {
        parse::emit(&parse::dump("github", value)?)
    } else {
        parse::show(value)
    }
}

pub(super) fn execute(input: Input, vars: &BTreeMap<String, String>) -> Result<Value, Error> {
    let client = if input.stdin {
        Client::reader(std::io::stdin().lock())?
    } else if let Some(file) = input
        .file
        .or_else(|| vars.get("GITHUB_TOKEN_FILE").map(Into::into))
    {
        Client::open(&file)?
    } else {
        Client::token(
            vars.get("GITHUB_TOKEN")
                .ok_or_else(|| Error::local(Cause::Custody))?,
        )?
    };
    let client = match input.bundle {
        Some(file) => client.bundle(&file)?,
        None => client,
    };
    let client = match input.timeout {
        Some(seconds) => client.timeout(seconds)?,
        None => client,
    };
    super::apply(&client, input.deed)
}

#[cfg(test)]
mod tests {
    use super::receipt;
    use serde_json::json;

    #[test]
    fn link() {
        let url = "https://github.com/PerishLab/concord/issues/83#issuecomment-2";
        let value = json!({
            "outcome": "accepted",
            "value": {"url": url, "body": "Comment body with multiple\nlines."}
        });
        assert_eq!(receipt(&value), format!("GitHub comment accepted · {url}"));
    }

    #[test]
    fn snapshot() {
        let url = "https://github.com/PerishLab/concord/issues/83#issuecomment-2";
        let summary =
            "Concord v0.200.0 · Codex v0.170.0 · gpt-6.2-sol · personal/perish · a1b2…c3d4";
        let body = format!(
            "Hello.\n\n<p align=\"right\"><sub><a href=\"https://github.com/PerishLab/concord\">Concord</a> {}</sub></p>\n\n<!-- concord.issue-comment/v2\n{}\n-->",
            summary.strip_prefix("Concord ").unwrap(),
            json!({"summary": summary}),
        );
        let mut value = json!({"outcome": "accepted", "value": {"url": url, "body": body}});
        assert_eq!(
            receipt(&value),
            format!("GitHub comment accepted · {url}\n{summary}")
        );
        value["value"]["body"] = body.replace("a1b2…c3d4\"}", "a1b2\\u001bXYZ\"}").into();
        assert_eq!(receipt(&value), format!("GitHub comment accepted · {url}"));
    }
}
