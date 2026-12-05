# Runseal

开工时及交付或关闭 Issue 前，阅读 [PerishLab 交付治理](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)。组织级 Issue、PR、验收和发布遵循该法源，本章程只规定 Runseal 的仓库约束。

## Question

一次显式调用如何用选定的身份隔离一个命令进程树，或用明确绑定的凭据执行一个外部操作？
如何保留足以核验与恢复的证据，同时把凭据、远端授权、资源所有权和后续决策留在各自边界内？

## Responsibility

- 每次调用只负责一个 profile 下的命令进程树，或一个原生提供方动词。Runseal 管本次环境、参数和链接投影，以及原生操作所需的私有保管、身份校验、协议和有限回执。
- 能由 profile 三元组隔离的外部 CLI 继续作为外部命令。自有 perish.code CLI 无法隔离时修复其自身边界；
  `@tool` 留给无法这样隔离的第三方依赖，Feishu 由 #99 明确纳入。
- SDK 与原生命令共享闭合请求及解码；CLI 负责语法转换、授权仪式及受管 Skill，Depot 机制交给 Plumb。可复用库不引入 Plumb、Locus，核心执行不接入观察回调。

## Invariants

### Profile 与准备观测

- profile 恰含 `env`、`argv`、`symlink`；冒号是进入 profile 模式的唯一信号（`:` 或 `:name`）。
  无标记的未知 token 属于控制面，立即拒绝。
- `argv` 只重写子命令的数据面参数。显式提交命令，按选定 profile 解析 `resource://` 与 `local://` 引用；
  环境设值与移除只投影到本次执行，不改调用者环境。
- 环境补丁不清空全部继承环境；原生工具从所选 profile 读取其声明变量。链接先核验来源存在且目的未占用，再投影；
  正常返回或部分注册失败时逆序清理，拒绝删除已改来源或非链接的目标，并报告清理失败。
- 外部准备完成 argv 解析后、投影或 spawn 前，CLI 可发至多一条无 source 的 `runseal.exec=prepared.v1` Atom。
  库暴露准备，原有 `run` 仍恰好准备并执行一次。
- 仅准备 Atom 绑定 `runseal.program`、`runseal.target`、`runseal.wrapper`。
  程序只识别字面 `gh`、`concord`、`plumb`、`env` 或 `other`；目标只直接识别或经过一段简单 env 赋值前缀识别，陌生路径及语法保持不透明。
- 载荷为顺序固定的 `[overrides, program, target, verb]`，仅含有限公开常量。
  只保留精确赋值 `GODEBUG=http2client=0`，其他赋值一律记作 `other`，不取名称、值或进程环境。
- 最多检查 32 个 argv token，每个最多 128 UTF-8 字节；超限统一落为固定不透明形状。载荷至多 30 个赋值标记和一个许可动词；
  序列化小于 4096 字节，exec/program/target/wrapper 基数分别为 1/5/4/3。
- Atom 携带 profile span；只用显式声明的 `env.vars.GROK_BOT_IDENTITY` 绑定可选 `runseal.member`，接受无控制字符的 1–64 UTF-8 字节。
  缺失或非法则省略，不读继承值；标签只作自报归属并留在该 Atom。
- 子观察通过 `locus.parent` 接回 profile span。观察显式启用且不改变执行；准备回执不证明子进程启动、实际环境、内部子进程或会话身份。

### 保管、授信与结果

- Runseal 负责绝对私有路径的安全打开、祖先/所有者/权限检查及状态更新；文件互斥委托 Radicula。
  `Private::lock` 保持 `File` 返回和既有 busy/error 兼容，描述符副本可延长物理锁。
- `Private::hold` 打开同一保护文件，立即准入或拒绝，返回 Radicula 的 owned-file Permit。
  Tencent、Feishu Store 及 Alibaba client 全会话保留 Permit，涵盖提前失败和展开。
- Drop、显式 release 或展开终止持有区间，即使无关描述符副本仍活着；副本不构成 Permit。消费者不自行解锁，不把会话缩成单次 IO，也不从准入或释放触发云调用。
- 登录、MFA 和同意由人完成。凭据只进入对应保管；命令参数、公开回执和诊断禁止泄露原始凭据、提供方消息或响应体。仅投影结构化公开事实、有限安全错误码和校验过的请求 ID。
- 签发、refresh、renew、身份验证及本地 logout 各自显式。替换签名材料使旧验证绑定失效，本地清理不证明远端撤销。身份、资源所有权、权限和业务授权各须独立取证。
- 请求选择器与提供方观察分别保留；精确读取核对原生身份，列表保留计数、分页和覆盖证据。缺失、null、零及显式空按契约区分；不把畸形、串域、越界、重复或无进展结果化为空。
- 已知本地前置失败为 unsent，文档化拒绝为 rejected，歧义传输、服务端、未知、畸形或不完整写结果为 unknown。
  accepted 只表示确认，observed 只表示已核对的响应事实。
- 分派前持久化确切意图；未知写入先独立观察确切目标，禁止从错误或缺失回执推断未发送并重放。模式覆盖、空页及 not-found 诊断不足以单独证明全量覆盖、权威缺席或删除许可。

### Alibaba OAuth 与 RAM

- `@alibaba` 直接实现中国大陆 OAuth 与 STS，不启动、解析或依赖官方 `aliyun` CLI（含登录与测试）。
  协议基线为 `aliyun-cli` v3.5.3 的公开客户端身份、端点、手工回送及 ACS3 签名。
- `begin` 以固定公开客户端身份使用 PKCE，随机生成 state 和 verifier，只持久化 state 摘要及 verifier，输出一个授权 URL。
  人工用 `complete --response-file` 回送，禁止开监听或请求回调。
- 回送须精确匹配 `http://127.0.0.1:12345/cli/callback` 的 scheme、host、port、path；
  拒绝 userinfo、fragment、提供方错误、重复或缺少 code/state。解码 state 后求摘要再比对，截止时间、单次使用及消耗标记由本地执行。
- 一份有界私有 JSON，锁位于状态文件旁，第二个并发会话拒绝。超限写入在替换有效状态前拒绝，秘密 Drop 时清零。
  access/refresh token、access-key secret 和 security token 永不输出。
- 每个 token 变更先持久化 pending，再发送；仅在本地结果结清时清除。已有原始返回在字段验证前保留于对应阶段；
  `recover` 只离线重验同一份返回，缺失时保持未知，须显式丢弃本地保管才能另开授权。
- v1 RAMUser 的 STS 仅来自 token 交换。一次 `GetCallerIdentity` 使用空 query 和签名 action header；
  验证声明账号的 RAM 用户及同账号用户 ARN，拒绝 root 与 assumed role。
- 发现只要求所属账号。SDK 身份发现不接收预期 principal；CLI 验证后比对显式 `--principal` 或 profile 值。PrincipalId 与 UserId 各自独立，允许同值；
  绑定以签名材料为印记，status 只报校验过的类型事实。
- `Client::open` 声明所属账号；单独验证后，`Client::ram` 接收精确 principal 和一个 typed `Request`，
  使用独立的 RAMUser 管理员保管。
- 九项初始信任操作为 provider、role、custom policy 各自精确读与创建，精确 policy-version 读，
  role-policy 列表与 custom-policy attach。
- provider 固定 IMS2019-08-15 / `ims.aliyuncs.com`；role/policy 固定 RAM2015-05-01 / `ram.aliyuncs.com`。
  原生 query 用 ACS3 和 RFC3986，不复用 OAuth form 编码；禁止任意 action/endpoint。
- 角色创建关闭 console login，显式指定 duration；issuer、client IDs、CA fingerprints 和 policy documents 由调用者选择。
  名称与 ARN 精确绑定账号/资源，RoleId 独立。
- `Receipt.requested` 记录提交选择器，`Data` 记录观察；`Slot` 区分缺失、null、零和空。未知字段标记覆盖不完整，外来或畸形确认维持未知。
- `ListPoliciesForRole` 缺失或 null 拒绝，不编造分页；默认策略文档取 `DefaultPolicyVersion`，
  弃用的 `Policy.PolicyDocument` 不参与。
- 初始 RAM 子集无更新、删除、解绑、退役；禁止隐式验证、预读、采纳、修复、刷新或补偿。资源闭合与策略评审归 Hardrig。

### Alibaba Ensign 联邦

- v2 role 与 v1 RAMUser 各用独立保管，旧版本拒绝 v2。严格 `Binding` 键为 `source`、`issuer`、`subject`、`audience`、`account`、`provider`、`role`、`id`（RoleId）、`session`、`duration`（秒）。
- 绑定规范 HTTPS issuer、稳定外部 subject、一个资源 audience、provider/role ARN、账号与会话。别名显式，仅 loopback alias 可用 HTTP；
  发现不建立信任。
- `--binding-file`、`--ensign-home` 或所选 profile 的 `ALIBABA_CLOUD_FEDERATION_FILE`、`ENSIGN_HOME` 提供明确输入，
  不回退环境 home。库用已发布 `ensign-client` 和 `radicula-oidc`，不解析 Ensign 登录文件、不导出 bearer、不依赖 Keel。
- `auth federate` 只取得上游 token；先取 Ensign 身份、发现及可信源公钥，
  再做一次 audience 交换并核验签名、算法/密钥、issuer、subject、单 audience、access kind 与寿命。交换返回留在私有保管。
- `auth renew` 向固定 CN STS 发一次匿名 `AssumeRoleWithOIDC`；不刷新 Ensign 或修信任。
  独立的 `role` 发一次签名 `GetCallerIdentity`，核验 owner、稳定 RoleId 和精确会话 ARN。
- STS 的 `:role/name/session` 与 caller 的 `:assumed-role/name/session` 各自校验。
  RoleId 不取 PrincipalId、UserId 或不透明 AssumedRoleId 代替。成功交换不足以证明已验证 caller 或资源权限。

### 腾讯云共用边界与 CAM

- `@tencent` 通过原生 HTTPS 使用官方 Tencent Cloud CLI 账号授权应用，不依赖 Python。私有返回文件在持久保管后消费；
  签发密钥另需显式委托用户与已预留的私有目的地。
- `runseal::tencent::Client` 打开绝对私有状态及明确 owner。`identity` 校验 caller 并记录凭据印记与观察时刻；
  读写消费当前绑定，需新鲜证据时显式重验。
- 类型错误区分输入、保管、绑定、认证/过期、权限、网络、限额、响应、未支持及其他提供方拒绝，继续隐藏原始消息。
- 通用 receipt 记录 caller、时间、产品、请求 region、service/action/version、安全 RequestId 与有限数据。
  共用 `Error`/`Outcome` 和 `Receipt` 保留既有公开别名、字段、序列化及 State v1；clap 与授权留在 command。
- `@tencent compute` 和 `Client::read` 共享纯 `Product`/`Window`/`Query`。region discovery 用区域服务；
  实例、区域、可用区、规格、镜像、蓝图、套餐只读一页或一份目录。
- 镜像限 CVM 公共镜像或 Lighthouse 纯 OS 蓝图；套餐可用一个蓝图筛选。实例地址只接受 CVM `PublicIpAddresses`/`PrivateIpAddresses` 或 Lighthouse `PublicAddresses`/`PrivateAddresses` 的本产品字段，外来字段即使 null/空也拒绝；公开投影保持兼容。
- CAM 有限错误码和安全 RequestId 进入类型及 CLI 错误；修订失败的登记意图前检查确切资源。CAM policy 实体和删除均要求明确 owner、当前 caller；
  固定大陆全局端点，不发送 `X-TC-Region`，回执 region 为空。
- `cam policy entities --id ID --page N` 只发一次 `ListEntitiesForPolicy`，`EntityFilter=All`、`Rp=100`、页码为正。
  保留请求引用、页/总量/下一页、实体 ID/关系/UIN；关系保持用户、组、角色独立，拒绝重复关系与 ID 对。
- 名称、挂接时间只作受支持的不透明形状；陌生关系或字段标注覆盖不完整。`cam policy delete --id ID` 的 `PolicyId` 数组只含一个 ID。
  消费者先核实原始所有权、未变的元数据/文档及新鲜完整的关联覆盖；删除不解绑，也不证明权限撤销。

### 腾讯云网络与 DNSPod

- `Client::network` 与 `@tencent network --region REGION` 共享 VPC、Subnet、SecurityGroup 的创建、精确读、一页列表、支持的元数据修改与删除。创建不代造 `ClientToken`；`Request::validate` 不打开保管或访问网络。
- 安全组读取完整规则集；重置同时提交有序 ingress/egress，缺一侧表示该侧空。使用观察到的非零版本和 `ModifySecurityGroupPolicies`、`SortPolicys=true`；版本零会清空并忽略数组，拒绝；`ReplaceSecurityGroupPolicies` 的按索引操作不在闭包内。
- 规则限 TCP/UDP/ICMP/ALL IPv4 与 ACCEPT/DROP，保留顺序和可选公开描述。
  CLI 用单个带引号参数 `protocol;ports;cidr;action[;description]`，ICMP/ALL 省略端口用 `-`，
  TCP/UDP 全端口用 `all`。
- 活动地址/服务模板、引用组、IPv6 或其他协议使完整规则集读取拒绝；空模板元数据保持惰性。CAS 冲突保留安全码，不提供任意请求体、规则表达式或跨产品写入模型。
- `vpc survey`、`subnet survey`、`group associations` 各发一次对应的 Describe，核对确切 ID/父范围，保留可选计数及分产品统计。
  未知字段/产品标为覆盖不全；组汇总、实例统计和 SG 引用独立，禁止从 `TotalCount` 推算。
- `network interfaces --instance INS --offset N --limit N`（`network::Operation::Interfaces`）只以 `attachment.instance-id` 过滤一次 `DescribeNetworkInterfaces`，limit 1–100。核验独立 ENI ID、VPC/子网、确切实例挂接及已知 zone 的 region。
- ENI 保留可空归属、设备、主卡、类型、状态、保护、组和地址；`AddressId` 及公网地址的空字符串独立可见。
  保留公网 IPv4/IPv6、额外地址和 EIP ID，不把陌生标签当空闲。
- ENI 不投影 tag、名称、描述和原始 JSON；未知字段或非空未投影 CDC/legacy IPv6 标记不全，地址覆盖传播到 ENI。
  接口与地址能力只观察，不创建、删除、解绑或释放。
- `runseal::tencent::dns` 的 `Request`/`Operation`/`Zone`/`Fields` 独立于 CLI；
  `Client::dns` 及原生 DNS 的所有操作都要求 owner/当前 caller 与 `--domain`，可附非零 `--domain-id`，拒绝仅 ID。
- 固定全局 DNSPod endpoint/version，无 `X-TC-Region`。DescribeDomain/DescribeRecord/DescribeRecordList/CreateRecord/ModifyRecord/DeleteRecord 都发送 Domain，提供 DomainId 时原生优先 ID；调用方另证名称对应与归属。
- 完整 locator 为 account、非零 DomainId 与 RecordId；名称限定的列表/写确认保留 partial `Reference`，`complete` 拒绝。
  精确 DescribeRecord 返回两种 ID，可补齐名称限定读取；拒绝返回 ID 冲突及域名鉴定不符。
- 域名观察的 Tencent Uin 与 DNSPod UserId 独立，缺 Uin 保持未知。回执保留请求名称/ID 与响应事实的区别。
  写限 A/AAAA/CNAME/TXT，读保留其他有界类型及系统/默认 NS；公开 DNS 字段不得带凭据。
- DNS 列表设 `ErrorOnEmpty=no`，返回 offset/limit/total/next 的检查页（limit 1–3000）。计数冲突、重复、缺失和无进展拒绝；
  创建可能有约 30 秒索引延迟，空索引或 `RecordIdInvalid` 不能单独证无。
- DNS 写不承诺 CAS、ClientToken、分布式锁或整域调和；接受后由消费者另行核验确切状态。

### 腾讯云 CVM、Lighthouse 与 TAT

- `Client::cvm` 与原生 CVM 每次需 region、owner、当前验证凭据及一个有限请求；`Request::validate` 纯本地。
  创建/询价限一台 `POSTPAID_BY_HOUR`，显式 zone、project、VPC/子网、镜像/规格、系统盘、组、导入密钥与公网带宽。
- 系统盘限 `CLOUD_PREMIUM`/`CLOUD_SSD` 10–4096 GiB，1–5 个唯一组，0（仅私网）或 1–100 公网 Mbps。禁额外盘、任意 UserData、密码、模板、角色；
  显式禁用云安全、监控与自动化服务。
- `LoginSettings` 只含 `KeyIds`，省略互斥的 `KeepImageLogin`（包括字符串 false）。
  `RunInstances` 显式 `DryRun` 与调用者持久化的 1–64 可见 ASCII token；不代造或承诺通用寿命。
- DryRun 成功为 Checked，正常创建须恰有一个 InstanceId。实例状态、最新操作结果、SSH 可达与应用就绪分别取证。
- `InquiryPriceRunInstances` 无 token 或 DryRun，不购买；保留每小时实例价、每 GB 流量价、可选折扣和阶梯 0–96、96–360、360 小时以后。
  不补造后续价格或币种。`DescribeAccountQuota` 的按区计数不证明库存或购买授权。
- 精确实例/密钥/状态读核对 ID、计数、zone 与附件；缺必要事实、重复挂接或部分操作事实拒绝。保留 VPC/子网/project、盘及删除标记、组、密钥、地址、带宽、计费、终止保护；
  最新 SUCCESS/OPERATING/FAILED 及可选 RequestId 独立于实例状态。
- CVM 与 Lighthouse 导入限有界 OpenSSH RSA 公钥 2048–4096 位，指数正且奇，CLI 读取有界公钥文件且不打印。
  CVM 名称限 25 ASCII 字母、数字或下划线，project ID 适配原生有符号整数。
- CVM 改名/终止限精确 ID；终止明确 `ReleaseAddress=false` 与 `ReleasePrepaidDataDisks=false`，外部附件仍须独立核实。
  停止可能计费，释放普通公网 IP 会丢失地址；接受删除密钥不证明引用已解。
- `Client::lighthouse` 与原生命令共享精确 `DescribeInstances`/`DescribeKeyPairs` 和显式密钥页；
  原生 lhins/lhkp、region、当前 caller 必需。`Lookup<T>` 记录确切 ID/值/计数/覆盖，检查过的空集只表示未列出。
- Lighthouse 保留 UUID/创建时间、zone/平台/状态、分开 IPv4/IPv6、可空登录与独立的最新操作/动作/状态/请求/开始时间；外来 CVM 地址/位置拒绝。
  空白操作事实不可用，空 `LoginSettings.KeyIds` 仍可能只是证据不可用。
- 密钥公开材料、聚合实例 ID、实例/用户关联各自独立；同实例多用户分列，空公钥不能匹配。PrivateKey、tags 和提供方消息不输出；关联/登录的未知覆盖向外传播。
- 实例诊断至多保留 16 个每个不超过 64 ASCII 字母数字字节的公开 CamelCase 属性名，其余省略或只计数。
  ActivityLabels、BlueprintImageUrl、DisplayArea、DisplayLabel 只保留既定字段与 JSON 类型，禁止取值、嵌套投影或访问 URL。
- Lighthouse 公钥导入返回原生 ID 和输入 SHA256 指纹；绑定精确 key/instance/显式 Linux user，固定 ONLINE，无 OFFLINE 回退。
  ONLINE 避免关机但不保证现有凭据保留；删除精确密钥不解绑，不代造 token。
- 防火墙一页 `DescribeFirewallRules` 保留请求、total、next、版本、可空规则字段和覆盖，缺失/null 顶层计数、版本、规则数组拒绝。
  消费者按实例及同一版本核对全部页。
- `CreateFirewallRules`/`DeleteFirewallRules` 只写一个 TCP/UDP 端口、规范 IPv4 CIDR、ACCEPT/DROP 选择器，
  绑定 region、实例及当前非零 FirewallVersion；仅创建可附公开描述。回执保留请求版本，冲突/busy 保留安全码，不重置规则集或影响邻居规则。
- `Client::tat` 与命令共享固定 endpoint/version，独立于 Lighthouse compute 的可用性。
  TAT region 读校验唯一 ID/计数，对一个 lhins 的 agent 读用 `Offset=0`/`Limit=1`；拒绝外来/重复行及缺失或冲突的计数/集合。
- TAT 保留可选事实、显式空 features 和已校验 RFC 3339 heartbeat；未知标签标记覆盖不全，地区展示名不输出。消费者判定新鲜度、资格及 SSH trust。
- TAT `RunCommand` 对一台 Lighthouse 发一份公开 UTF-8 SHELL，显式用户名、Linux 绝对远程目录、超时，
  固定 `SaveCommand=false`、`EnableParameter=false`；禁止参数、COS 和秘密载荷。
- 确认绑定 command/invocation/instance 和输入 SHA-256；无 ClientToken，禁止按名称/时间窗采纳未知写入。
  `DescribeInvocationTasks` 以确切 invocation/instance 或 task ID 查一次，核对返回四者（task ID 按请求提供）。
- 任务保留有限状态、时间、有符号 exit、dropped 与命令元数据/摘要。输出显式 opt-in，Rust 为解码字节，JSON 为规范 base64；禁输出原始脚本、错误文案及外部 URL。
  外部 COS、非空上传错误和陌生字段/标签标覆盖不全，上传错误缺失/null/空不影响覆盖。

### Feishu

- `runseal::feishu::Client` 与 `@feishu` 共用闭合操作，固定大陆 HTTPS。
  自定义应用凭据私有导入、Bearer `client_credentials` 签发和当前 token bot 验证分别显式执行。
- 状态绑定预期 App ID；user 另需预期 open_id、独立凭据及 `user_info` 验证。显式 `--as` 优先于 profile `FEISHU_ACTOR`，二者缺省用 bot；
  status 标示 actor/预期人。bot 身份不证明租户、自然人、资源权属或权限。
- Bearer device 授权、一次 exchange/refresh、用户本地 logout 分开。请求 scopes 必含 `offline_access`，至多 32 项；
  授予元数据独立保留规范化结果，至多 512 项/16 KiB，每名至多 160 字节且满足有限字符语法。
- token 变更前占用本地不确定阶段；只有文档化 pending/slow-down 允许下次显式计划 exchange。
  开始 user 授权升级 state v2，私存成功 OAuth JSON 返回升级 v3，旧二进制拒绝读新版。
- 先保管返回及原始请求起始时间、安全请求 ID，再验证字段。`auth recover` 离线重验同一返回，不延寿，之后须独立验身份；缺失或不可读保持未知，显式丢弃/再授权，无 replay。
  status 只暴露有界形状/长度/计数。
- 权限拒绝只保留结构化违例中的已知静态 subject，标明未知和截断，禁止描述、帮助 URL。subject 不证明授予集合完整或设置生效，user grant 不证明 bot 权限。
- 消息 get 精确读一条，sender 用 open_id；plain-text reply 或 send 使用调用者 UUID，send 显式 chat 或 open_id 目标。
  确认核对已验 user 或应用/bot；平台 UUID 去重仅一小时，不证明持久 exactly-once、投递或已读。
- 聊天消息只读指定 chat 的一页；保留游标与 has-more，拒绝外来 chat、重复 ID 及无进展页。
  reaction create 核对 actor 与大小写敏感 emoji（`Get` 表示 GET 确认），不透明 reaction ID；一个消息一页列表，无 UUID 去重或补偿。
- `Client::search` / `im messages search` 只发一页 `POST /im/v1/messages/search`；
  可选空关键词、显式有序 Unix 秒转 UTC RFC 3339、页大小 1–50、可选 cursor。保留顺序 ID、actor、请求 ID、has-more/next；
  缺覆盖、无效/重复 ID 和无进展页拒绝；搜索索引不能证明缺席或完整历史。
- `Client::chat` / `im chats get` 用 `chat::Get`/`Chat`，固定 chats.get / open_id；只投影可选名称、mode/type、external。
  空名与缺名分开，`requested` 保留输入 chat；允许无 chat_id 回显，出现时须精确一致。元数据不证明成员资格或历史可见性。
- post reply 文件只含可选标题及 text/a 节点段落，语言 envelope 由 SDK 提供。
  精确 text/post edit 仅 bot/tenant，检查确认 ID/type 和 actor，无 UUID 去重；保留原有 Reply/Send 文本契约。
- 消费者负责持久目标/内容/UUID、发送者策略、分页和回读、历史/时间核验、事件去重、消息来源约定及接管顺序。
  禁止隐式找人、解析 peer、增补正文/反应/线程/资源、改 scopes 或切换认证/端点。

### GitHub 与 Cloudflare

- `@github` 的私有 `--token-file` 或所选 profile `GITHUB_TOKEN_FILE`/`GITHUB_TOKEN` 供凭据；
  有限 Issues、PRs、Projects、refs、Actions 和 releases 操作不向外投影秘密。Issue 查询用 `is:issue`；
  制品校验绑定 size/SHA256。
- `github::Client::locate` 与 `@github issues show` 精确读 Issue；
  301 仅接受绝对 `https://api.github.com/repos/{owner}/{name}/issues/{number}` 且坐标变化的 Location。
  `value.moved` 保留起止坐标，不跟跳转、不透传 raw Location 或 body。
- 畸形移动回执为 unknown shape；缺失与拒绝在 SDK 和 CLI `--json` 错误中保留独立 HTTP 状态。移动不证明目标访问或 node identity；
  `Client::ticket` 保持确切记录契约。
- `github::Client::roots` 接收 PEM；`github::Client::bundle` 与 `@github --root-ca-file FILE` 读绝对私有文件。
  一份至多 64 KiB、至少一张证书的 bundle 只为该 client 的 `https://api.github.com` 替换 WebPKI 根，仍验证链和主机名。
- 默认 client 用内置 WebPKI 根，忽略环境证书变量；无凭据的制品存储下载保留其传输信任。不可读文件或坏证书在请求前拒绝。
- Cloudflare 一次动词只暴露类型化资源事实。凭据与原始响应秘密禁止泄露；期望状态与调和由消费者负责。

## Non-goals

- profile 不承载命令、默认动作、包装、任务图、hook、shell 或脚本运行时。原生能力一旦超出原子调用，另立产品。
- 禁止任意 API/action/body/endpoint 网关，禁止隐式刷新、重试、预读、自动分页、等待、回退、补偿或权限扩张。
- 消费者拥有 Binding、LastManaged、精确持久意图/回执、采纳、跨页覆盖、顺序、预算、权限、最终状态与未知恢复；
  Hardrig 拥有基础设施计划、登录材料生成、注册、SSH 认证与独立 host trust。
- 回执和覆盖不授予资源权属、修改/删除许可、分布式锁、服务可用、完整库存、账单币种、权限撤销或主机信任。

## Authorities

- 经裁决的源码定义架构；`--help` 定义现行语法，安全状态、错误及审计记录定义运行事实。常规拒绝自带恢复指引，Runseal 无 Cookbook。
- 发布 marker 绑定的受管 Skill 提供持久入口和承诺，由 CLI 管理并经 Depot 分发，独立于本文。仓库身份和约束配置以 `plumb.toml` 为准。
- Runseal #204 为 Alibaba 引导协议，#212 为初始信任，#211 为联邦；Seatrial #132 为分布式互操作，Runseal #207 为真实账号鉴定。
  GitHub #275 与 #284 分别记录移动观察与 API 根信任。

### Gaps

- Feishu 全量对照仍为官方 lark-cli 的 API、shortcut、配置/认证/身份/profile、schema/发现/输出、事件和扩展；
  阶段一基线为 `larksuite/cli v1.0.98`（`ac81f5056ab88f37d581d25916f3dab85abfca76`），#99 保留映射。
- #105、#114、#126、#133、#189 分别界定 user、reaction、search、chat 和 post/edit 子集，Santi #373 拥有实际消息窗口验收。
  DPoP、Lark 品牌、其他消息类型/业务域及复合 shortcut 须另行作类型化原子映射；语法和 JSON 为 Runseal 契约。
- Alibaba ECS 等新增服务、信任更新与退役须独立立项；RAM 引导凭据和日常联邦 role 继续分立。

## Verification

- 用确切 execution/wrapper 选择器限定 producer 窗口，先查记录再解释重复前缀；普通重复调用也可命中。
- 离线 fixture 证明所测协议行为，真实账号权限、授权兼容、配额/库存/价格、购买、生产入口、Windtun、收敛和干净删除须按实际范围另取证。
- Alibaba 的 Ensign access-token 形状、ES256、issuer 可达及实际 RAM 信任须由真实互操作证据鉴定。
  Tencent CAM 退役的安装态鉴定限 Runseal #168 / Hardrig #197 的四个临时定义，
  排除常设 operator/observer/DNS grant 和生产实例。
- 章程变更更新 `.plumb/affirmed.toml`，以 `plumb doctor .` 核对结构，
  以 pre-commit `plumb guard` 及提交的 `Plumb-Guard-Proof` 核对实际交付树。

## Exit

- 结束进程树或单个提供方操作时结清本地持有；精确返回状态及有限证据。信息缺失、响应未知或授权不足时停在实际边界。
- 交接已观察事实、覆盖缺口和待定意图；后续验证、显式本地清理、再授权及远端动作均由具备权限的调用者单独决定。
