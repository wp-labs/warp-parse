use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use wp_proj::consts::{DEFAULT_ANALYSE_LINE_MAX, DEFAULT_ANALYSE_MODE, DEFAULT_WORK_ROOT};

use warp_parse::build::CLAP_LONG_VERSION;
// sinks helpers are available via facade::config
// use wp_engine::sinks::{DebugViewer, ViewOuter}; // no longer used directly
// use wp_conf::conf::sink::{SinkUseConf, SinksEnum}; // no longer used directly

//use crate::model::*;

// defaults moved to crate::consts

#[derive(Subcommand)]
pub enum Wpadm {
    /// 规则工具：解析规则的管理和调试 | Rule tools: management and debugging of parsing rules
    ///
    /// 提供解析规则（WPL）的验证、分析和调试功能，包括：
    /// • verify：验证规则语法和逻辑
    /// • analyse：分析规则模式和性能
    /// • parse：执行离线解析测试
    #[command(subcommand, name = "rule")]
    Rule(RuleCmd),

    /// 初始化工程；可选从远端版本源完成首次同步 | Initialize a project, optionally bootstrapping from a remote version source
    ///
    /// 创建 Warp Flow Engine 项目的基础目录结构和配置文件。
    /// 未指定 `--repo` 时执行本地初始化；
    /// 指定 `--repo` 时，在骨架创建后继续执行首次远端同步。
    #[command(
        name = "init",
        visible_alias = "初始化",
        about = "初始化工程；可选从远端版本源完成首次同步 | Initialize a project, optionally bootstrapping from a remote version source",
        long_about = "初始化工程；可选从远端版本源完成首次同步 | Initialize a project, optionally bootstrapping from a remote version source\n\n创建 Warp Flow Engine 项目的基础目录结构和配置文件。\n未指定 --repo 时执行本地初始化；指定 --repo 时，在骨架创建后继续执行首次远端同步。\n指定 --seed 时改为从外部种子目录初始化缺失的受管目录（已存在的目录完全不改动），可与 --repo 组合。\n\nCreates the base project layout and configuration for Warp Flow Engine.\nWithout --repo, this runs local initialization only.\nWith --repo, it creates the local skeleton first and then performs the first remote sync.\nWith --seed, missing managed directories are populated from an external seed directory (existing directories are never modified); it can be combined with --repo."
    )]
    Init(ProjectInitArgs),

    /// 批量检查项目配置和文件完整性 | Batch check project configuration and file integrity
    ///
    /// 全面检查项目的各个方面，包括配置文件语法和逻辑验证、连接器配置
    /// 完整性检查、模型文件存在性和格式验证、依赖关系和路径正确性检查
    #[command(name = "check", visible_alias = "检查")]
    Check(ProjectCheckArgs),

    /// 数据管理工具：清理、统计、验证 | Data management tools: cleanup, statistics, validation
    ///
    /// 管理项目生成和处理的数据，包括数据清理、统计、数据源检查和数据验证
    #[command(subcommand, name = "data")]
    Data(DataCmd),

    /// 模型管理工具：规则、源、汇、知识库 | Model management tools: rules, sources, sinks, knowledge base
    ///
    /// 管理和监控项目中的各种模型组件，包括输入源、输出汇、数据流路径和知识库
    #[command(subcommand, name = "model")]
    Model(ModelCmd),

    /// Rescue 数据管理工具 | Rescue data management tools
    ///
    /// 管理和统计 rescue 目录中的数据，包括按 sink 分组统计、文件详情等
    #[command(subcommand, name = "rescue")]
    Rescue(RescueCmd),

    /// Warp Parse 自更新工具 | Warp Parse self-update tools
    #[command(subcommand, name = "self")]
    SelfUpdate(SelfCmd),

    /// Warp Parse 引擎管理面工具 | Warp Parse engine admin tools
    #[command(subcommand, name = "engine")]
    Engine(EngineCmd),

    /// 管理面 token 工具：生成、查看、体检 | Admin API token tools: generate, show, check
    #[command(subcommand, name = "token")]
    Token(TokenCmd),

    /// 远程规则版本更新工具 | Remote rule version update tools
    #[command(subcommand, name = "conf")]
    Conf(ConfCmd),
}

#[derive(Subcommand, Debug)]
#[command(
    name = "self",
    about = "Warp Parse 自更新工具 | Warp Parse self-update tools"
)]
pub enum SelfCmd {
    /// 检查是否有新版本（仅检查，不安装）| Check for updates (check only, no install)
    #[command(
        name = "check",
        visible_alias = "检查",
        about = "检查是否有新版本（仅检查，不安装）| Check for updates (check only, no install)"
    )]
    Check(SelfCheckArgs),

    /// 下载并安装新版本 | Download and install the latest release
    #[command(
        name = "update",
        visible_alias = "更新",
        about = "下载并安装新版本 | Download and install the latest release"
    )]
    Update(SelfUpdateArgs),
}

#[derive(Subcommand, Debug)]
#[command(
    name = "engine",
    about = "Warp Parse 引擎管理面工具 | Warp Parse engine admin tools"
)]
pub enum EngineCmd {
    /// 查询运行时状态 | Query runtime status
    #[command(name = "status", visible_alias = "状态")]
    Status(EngineStatusArgs),

    /// 触发运行时 reload | Trigger runtime reload
    #[command(name = "reload", visible_alias = "重载")]
    Reload(EngineReloadArgs),
}

#[derive(Subcommand, Debug)]
#[command(
    name = "conf",
    about = "远程规则版本更新工具 | Remote rule version update tools"
)]
pub enum ConfCmd {
    /// 执行远程规则版本更新 | Run remote rule version update
    #[command(name = "update", visible_alias = "更新")]
    Update(ConfUpdateArgs),
}

#[derive(Subcommand, Debug)]
#[command(name = "token", about = "管理面 token 工具 | Admin API token tools")]
pub enum TokenCmd {
    /// 生成随机 token 并写入文件 | Generate a random token file
    #[command(name = "generate", visible_alias = "生成")]
    Generate(TokenGenerateArgs),

    /// 查看当前生效的 token | Show the effective token
    #[command(name = "show", visible_alias = "查看")]
    Show(TokenShowArgs),

    /// 检查 token 文件的可读性与权限 | Check token file readability and permissions
    #[command(name = "check", visible_alias = "检查")]
    Check(TokenCheckArgs),
}

#[derive(Args, Debug, Clone, Default)]
pub struct TokenGenerateArgs {
    /// 输出路径；省略时使用 `$HOME/.warp_parse/admin_api.token`
    /// | Output path; defaults to `$HOME/.warp_parse/admin_api.token`
    #[clap(long = "out", visible_alias = "输出")]
    pub out: Option<String>,

    /// 覆盖已存在的普通文件 | Overwrite an existing regular file
    #[clap(long = "force", default_value_t = false, visible_alias = "强制")]
    pub force: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct TokenShowArgs {
    /// 工作目录（用于解析 wparse.local.toml）
    /// | Work directory (used to resolve wparse.local.toml)
    #[clap(short, long, default_value = ".", visible_alias = "工作目录")]
    pub work_root: String,

    /// Bearer token 文件覆盖 | Override bearer token file
    #[clap(long = "token-file", visible_alias = "令牌文件")]
    pub token_file: Option<String>,

    /// 从该环境变量读取 token | Read the token from this environment variable
    #[clap(long = "token-env", visible_alias = "令牌变量")]
    pub token_env: Option<String>,
}

#[derive(Args, Debug, Clone, Default)]
pub struct TokenCheckArgs {
    /// 工作目录（用于解析 wparse.local.toml）
    /// | Work directory (used to resolve wparse.local.toml)
    #[clap(short, long, default_value = ".", visible_alias = "工作目录")]
    pub work_root: String,

    /// 待检查的 token 文件；省略时使用本地配置中的 token_file
    /// | Token file to inspect; defaults to the configured token_file
    #[clap(long = "file", visible_alias = "文件")]
    pub file: Option<String>,

    /// 要求 owner-only 权限（更严格的检查）
    /// | Require owner-only permissions (stricter check)
    #[clap(
        long = "require-owner-only",
        default_value_t = false,
        visible_alias = "仅属主"
    )]
    pub require_owner_only: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct EngineTargetArgs {
    /// 工作目录（用于解析 conf/wparse.toml）| Work directory (used to resolve conf/wparse.toml)
    #[clap(
        short,
        long,
        default_value = ".",
        visible_alias = "工作目录",
        help = "工作目录（用于解析 conf/wparse.toml）| Work directory (used to resolve conf/wparse.toml)"
    )]
    pub work_root: String,

    /// 管理面基础地址覆盖，例如 http://127.0.0.1:19090 | Override admin API base URL
    #[clap(
        long = "admin-url",
        visible_alias = "管理地址",
        help = "管理面基础地址覆盖，例如 http://127.0.0.1:19090 | Override admin API base URL"
    )]
    pub admin_url: Option<String>,

    /// Bearer token 文件覆盖 | Override bearer token file
    #[clap(
        long = "token-file",
        visible_alias = "令牌文件",
        help = "Bearer token 文件覆盖 | Override bearer token file"
    )]
    pub token_file: Option<String>,

    /// 从该环境变量读取 Bearer token；未设置时尝试 WPARSE_ADMIN_TOKEN
    /// | Read the bearer token from this environment variable; falls back to WPARSE_ADMIN_TOKEN
    #[clap(
        long = "token-env",
        visible_alias = "令牌变量",
        help = "从该环境变量读取 Bearer token；未设置时尝试 WPARSE_ADMIN_TOKEN | Read the bearer token from this environment variable; falls back to WPARSE_ADMIN_TOKEN"
    )]
    pub token_env: Option<String>,

    /// 跳过 TLS 证书校验（仅调试）| Skip TLS certificate verification (debug only)
    #[clap(
        long = "insecure",
        default_value_t = false,
        visible_alias = "跳过TLS校验",
        help = "跳过 TLS 证书校验（仅调试）| Skip TLS certificate verification (debug only)"
    )]
    pub insecure: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct EngineStatusArgs {
    #[clap(flatten)]
    pub target: EngineTargetArgs,

    /// JSON 输出 | JSON output
    #[clap(
        long = "json",
        default_value_t = false,
        visible_alias = "输出JSON",
        help = "JSON 输出 | JSON output"
    )]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct EngineReloadArgs {
    #[clap(flatten)]
    pub target: EngineTargetArgs,

    /// 是否等待 reload 结果 | Whether to wait for reload result
    #[clap(
        long = "wait",
        default_value_t = true,
        visible_alias = "等待",
        help = "是否等待 reload 结果 | Whether to wait for reload result"
    )]
    pub wait: bool,

    /// HTTP 等待超时（毫秒）| HTTP wait timeout in milliseconds
    #[clap(
        long = "timeout-ms",
        default_value_t = 15000,
        visible_alias = "超时毫秒",
        help = "HTTP 等待超时（毫秒）| HTTP wait timeout in milliseconds"
    )]
    pub timeout_ms: u64,

    /// 触发原因（审计用途）| Trigger reason for audit
    #[clap(
        long = "reason",
        visible_alias = "原因",
        help = "触发原因（审计用途）| Trigger reason for audit"
    )]
    pub reason: Option<String>,

    /// 重载前先执行远程规则版本更新 | Run remote rule version update before reload
    #[clap(
        long = "update",
        default_value_t = false,
        visible_alias = "先更新",
        help = "重载前先执行远程规则版本更新 | Run remote rule version update before reload"
    )]
    pub update: bool,

    /// 本次更新目标版本 | Target version for this update
    #[clap(
        long = "version",
        visible_alias = "版本",
        help = "本次更新目标版本 | Target version for this update"
    )]
    pub version: Option<String>,

    /// 更新目标组（双 repo 模式必填）| Target group for update (required in dual-repo mode)
    #[clap(
        long = "group",
        visible_alias = "组",
        value_parser = ["models", "infra"],
        help = "更新目标组：models 或 infra | Target group: models or infra"
    )]
    pub group: Option<String>,

    /// 自定义请求 ID | Override request ID
    #[clap(
        long = "request-id",
        visible_alias = "请求ID",
        help = "自定义请求 ID | Override request ID"
    )]
    pub request_id: Option<String>,

    /// JSON 输出 | JSON output
    #[clap(
        long = "json",
        default_value_t = false,
        visible_alias = "输出JSON",
        help = "JSON 输出 | JSON output"
    )]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct ConfUpdateArgs {
    /// 工作目录 | Work directory
    #[clap(
        short,
        long,
        default_value = ".",
        visible_alias = "工作目录",
        help = "工作目录 | Work directory"
    )]
    pub work_root: String,

    /// 本次更新目标版本 | Target version for this update
    #[clap(
        long = "version",
        visible_alias = "版本",
        help = "本次更新目标版本 | Target version for this update"
    )]
    pub version: Option<String>,

    /// 更新目标组（双 repo 模式必填）| Target group for update (required in dual-repo mode)
    #[clap(
        long = "group",
        visible_alias = "组",
        value_parser = ["models", "infra"],
        help = "更新目标组：models 或 infra | Target group: models or infra"
    )]
    pub group: Option<String>,

    /// JSON 输出 | JSON output
    #[clap(
        long = "json",
        default_value_t = false,
        visible_alias = "输出JSON",
        help = "JSON 输出 | JSON output"
    )]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct SelfSourceArgs {
    /// 更新通道 | Update channel
    #[clap(
        long = "channel",
        value_enum,
        default_value_t = UpdateChannel::Stable,
        visible_alias = "通道",
        help = "更新通道：stable|beta|alpha（默认 stable）| Update channel: stable|beta|alpha (default: stable)"
    )]
    pub channel: UpdateChannel,

    /// 远端 manifest 基础地址（默认 wp-install updates 根；最终拼成 {channel}/manifest.json）| Remote manifest base URL (defaults to wp-install updates root; resolved as {channel}/manifest.json)
    #[clap(
        long = "updates-base-url",
        visible_alias = "updates基地址",
        help = "远端 manifest 基础地址（默认 wp-install updates 根；最终拼成 {channel}/manifest.json）| Remote manifest base URL (defaults to wp-install updates root; resolved as {channel}/manifest.json)"
    )]
    pub updates_base_url: Option<String>,

    /// 本地 manifest 根目录覆盖（调试用；设置后优先本地）| Local manifest root override (debug only; takes precedence)
    #[clap(
        long = "updates-root",
        visible_alias = "updates目录",
        help = "本地 manifest 根目录覆盖（最终拼成 {channel}/manifest.json）| Local manifest root override (resolved as {channel}/manifest.json)"
    )]
    pub updates_root: Option<String>,

    /// JSON 输出 | JSON output
    #[clap(
        long = "json",
        default_value_t = false,
        visible_alias = "输出JSON",
        help = "JSON 输出 | JSON output"
    )]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct SelfCheckArgs {
    #[command(flatten)]
    pub source: SelfSourceArgs,
}

#[derive(Args, Debug, Clone)]
pub struct SelfUpdateArgs {
    #[command(flatten)]
    pub source: SelfSourceArgs,

    /// 自动确认安装 | Skip confirmation prompt
    #[clap(
        long = "yes",
        default_value_t = false,
        visible_alias = "确认",
        help = "自动确认安装 | Skip confirmation prompt"
    )]
    pub yes: bool,

    /// 仅输出将执行的动作，不真正下载/替换 | Print planned actions without applying changes
    #[clap(
        long = "dry-run",
        default_value_t = false,
        visible_alias = "演练",
        help = "仅输出将执行的动作，不真正下载/替换 | Print planned actions without applying changes"
    )]
    pub dry_run: bool,

    /// 强制继续（例如版本未前进或疑似包管理器安装）| Force update even when safeguards would stop it
    #[clap(
        long = "force",
        default_value_t = false,
        visible_alias = "强制",
        help = "强制继续（例如版本未前进或疑似包管理器安装）| Force update even when safeguards would stop it"
    )]
    pub force: bool,

    #[clap(long = "install-dir", hide = true)]
    pub install_dir: Option<String>,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    Stable,
    Beta,
    Alpha,
}

#[derive(Parser)]
#[command(
    name = "wpadm",
    about = "Warp Flow Engine 项目管理工具\n\nwpadm 是 Warp Flow Engine 的官方命令行工具，提供完整的项目生命周期管理功能，包括：
• 项目初始化和配置管理
• 数据源的检查、统计和验证
• 模型（规则/源/汇）的管理和监控
• 知识库（KnowDB）的创建和维护

Warp Flow Engine Project Management Tool

wpadm is the official CLI tool for Warp Flow Engine, providing comprehensive project lifecycle management:
• Project initialization and configuration management
• Data source checking, statistics, and validation
• Model (rules/sources/sinks) management and monitoring
• Knowledge base (KnowDB) creation and maintenance",
    version = CLAP_LONG_VERSION,
    author = "Warp Flow Engine Team",
    after_long_help = "ENVIRONMENT VARIABLES/环境变量:\n  \
        WP_LANG=<locale>  设置提示语言: en_US.UTF-8 (English) / zh_CN.UTF-8 (中文, 默认); fallback 到 LANG\n  \
        NO_COLOR=1        禁用彩色输出\n  \
        UPDATE_BASE_URL=<url>  覆盖自动更新基础 URL\n  \
        WPADM_SELF_UPDATE_ROOT=<path>  覆盖自动更新本地根目录",
)]
pub struct WpadmCli {
    /// 安静模式，减少输出信息 | Quiet mode with reduced output
    #[clap(
        short = 'q',
        long,
        action,
        help = "安静模式，减少输出信息 | Quiet mode with reduced output"
    )]
    // 说明：-q/--quiet 在 apps/wpadm/main.rs 中于 clap 解析前被提前消费
    //（通过 wp_cli_core::split_quiet_args 过滤），此处保留仅用于 help 展示与向后兼容。
    pub quiet: bool,
    #[command(subcommand)]
    pub cmd: Wpadm,
}

#[derive(Subcommand, Debug)]
#[command(
    name = "knowdb",
    about = "知识库管理工具（V2）| Knowledge base management tools (V2)"
)]
pub enum KnowdbCmd {
    /// 生成目录式 KnowDB 骨架 | Generate directory-based KnowDB skeleton
    #[command(
        name = "init",
        visible_alias = "初始化",
        about = "生成目录式 KnowDB 骨架 | Generate directory-based KnowDB skeleton"
    )]
    Init(KnowdbInitArgs),

    /// 校验 KnowDB 目录结构与必要文件 | Validate KnowDB directory structure and required files
    #[command(
        name = "check",
        visible_alias = "检查",
        about = "校验 KnowDB 目录结构与必要文件 | Validate KnowDB directory structure and required files"
    )]
    Check(KnowdbCheckArgs),

    /// 清理 KnowDB 目录与缓存文件 | Clean up KnowDB directories and cache files
    #[command(
        name = "clean",
        visible_alias = "清理",
        about = "清理 KnowDB 目录与缓存文件 | Clean up KnowDB directories and cache files"
    )]
    Clean(KnowdbCleanArgs),
}

#[derive(Subcommand, Debug)]
#[command(
    name = "model",
    about = "模型组件管理和监控工具 | Model component management and monitoring tools"
)]
pub enum ModelCmd {
    /// 列出并检查源连接器 | List and check source connectors
    #[command(
        name = "sources",
        about = "列出并检查源连接器 | List and check source connectors"
    )]
    Sources(SourcesCommonArgs),

    /// 列出汇组和路由配置 | List sink groups and route configurations
    #[command(
        name = "sinks",
        about = "列出汇组和路由配置 | List sink groups and route configurations"
    )]
    Sinks(SinksCommonArgs),

    /// 显示数据流路径：规则→OML→汇 | Display data flow paths: rules→OML→sinks
    #[command(
        name = "route",
        about = "显示数据流路径：规则→OML→汇 | Display data flow paths: rules→OML→sinks"
    )]
    Route(SinksRouteArgs),

    /// 知识库管理工具（V2）| Knowledge base management tools (V2)
    #[command(subcommand, name = "knowdb")]
    Knowdb(KnowdbCmd),
}

#[derive(Args, Debug, Clone, Default)]
pub struct KnowdbInitArgs {
    /// 工作目录（包含 conf 与 models）| Work directory (contains conf and models)
    #[clap(
        short,
        long,
        default_value = ".",
        visible_alias = "工作目录",
        help = "工作目录（包含 conf 与 models）| Work directory (contains conf and models)"
    )]
    pub work_root: String,

    /// 生成完整模板（包含示例数据和SQL）| Generate complete templates (with sample data and SQL)
    #[clap(
        long = "full",
        default_value_t = false,
        visible_alias = "完整",
        help = "生成完整模板（包含示例数据和SQL）| Generate complete templates (with sample data and SQL)"
    )]
    pub full: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct KnowdbCheckArgs {
    /// 工作目录（包含 conf 与 models）
    #[clap(short, long, default_value = ".", visible_alias = "工作目录")]
    pub work_root: String,
}

#[derive(Args, Debug, Clone, Default)]
pub struct KnowdbCleanArgs {
    /// 工作目录（包含 conf 与 models）
    #[clap(short, long, default_value = ".", visible_alias = "工作目录")]
    pub work_root: String,
}

#[derive(Subcommand, Debug)]
#[command(
    name = "rule",
    about = "解析规则（WPL）管理工具 | Parsing rules (WPL) management tools"
)]
pub enum RuleCmd {
    /// 使用规则执行离线解析测试 | Execute offline parsing tests with rules
    #[command(
        name = "parse",
        visible_alias = "解析",
        about = "使用规则执行离线解析测试 | Execute offline parsing tests with rules"
    )]
    Parse(ParseArgs),
}

#[derive(Subcommand, Debug)]
#[command(name = "project")]
pub enum ProjectCmd {
    /// 一键初始化完整工程骨架 | Init full project skeleton
    #[command(name = "init", visible_alias = "初始化")]
    Init(ProjectInitArgs),
    /// 环境体检 | Environment doctor
    #[command(name = "doctor", visible_alias = "体检")]
    Doctor,
    /// 批量检查项目（conf/sources/sinks/wpl/oml）| Batch check projects
    #[command(name = "check", visible_alias = "检查")]
    Check(ProjectCheckArgs),
}

#[derive(Args, Debug, Clone, Default)]
pub struct ProjectCheckArgs {
    /// 根目录 | Root path (contains multiple projects)
    #[clap(short, long, default_value = DEFAULT_WORK_ROOT, visible_alias = "工作目录")]
    pub work_root: String,
    /// 检查项：conf,connectors,sources,sinks,wpl,oml,wpgen,all | What to check
    #[clap(long = "what", default_value = "all", visible_alias = "检查项")]
    pub what: String,
    /// 强制日志输出到控制台 | Log to console
    #[clap(long, default_value_t = false, visible_alias = "控制台日志")]
    pub console: bool,
    /// 命中第一处失败立即退出 | Fail fast
    #[clap(long, default_value_t = false, visible_alias = "快速失败")]
    pub fail_fast: bool,
    /// JSON 输出 | JSON output
    #[clap(long = "json", default_value = "false", visible_alias = "输出JSON")]
    pub json: bool,
    /// 仅输出失败项 | Only print failed items
    #[clap(long = "only-fail", default_value_t = false, visible_alias = "仅失败")]
    pub only_fail: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct ProjectInitArgs {
    /// 工作目录 | Work directory
    #[clap(
        short,
        long,
        default_value = DEFAULT_WORK_ROOT,
        visible_alias = "工作目录",
        help = "工作目录 | Work directory",
    )]
    pub work_root: String,

    /// 本地初始化模式：full/normal/model/conf/data | Local initialization mode: full/normal/model/conf/data
    #[clap(
        short,
        long = "mode",
        conflicts_with_all = ["repo", "seed"],
        visible_alias = "模式",
        help = "本地初始化模式：full/normal/model/conf/data；默认 normal，仅未指定 --repo/--seed 时可用 | Local initialization mode: full/normal/model/conf/data; default is normal, available only when --repo/--seed is not set"
    )]
    pub mode: Option<String>,

    /// 远程项目仓库地址；指定后执行首次远程引导初始化 | Remote project repo URL; enables first-time remote bootstrap
    #[clap(
        long = "repo",
        visible_alias = "仓库",
        help = "远程项目仓库地址；指定后先创建本地骨架，再同步远端目标版本 | Remote project repo URL; when set, create the local skeleton first, then sync the target remote version"
    )]
    pub repo: Option<String>,

    /// 首次远程初始化的目标版本；未指定时自动解析远端最新发布版本 | Target version for first remote initialization
    #[clap(
        long = "version",
        requires = "repo",
        visible_alias = "版本",
        help = "首次远程初始化的目标版本；未指定时自动解析远端最新发布版本 | Target version for first remote initialization; when omitted, resolve the latest released version"
    )]
    pub version: Option<String>,

    /// 外部种子目录：只在目标受管目录/站点本地文件缺失时从 seed 初始化 | External seed directory; only missing managed dirs/site-local files are populated from seed
    #[clap(
        long = "seed",
        visible_alias = "种子",
        help = "外部种子目录：目标受管目录或站点本地文件已存在则整目录跳过，缺失时从 seed 复制 | External seed directory: existing managed dirs or site-local files are skipped; missing ones are copied from seed"
    )]
    pub seed: Option<String>,
}

// 旧 Sink 工具组（Kafka/DB/Syslog）已迁移至 wpsink，这里不再暴露。

// 旧 os 子命令已移除。

#[derive(Subcommand, Debug, Clone)]
#[command(name = "stat")]
pub enum StatCmd {
    /// 同时统计源与文件型 sink | Combined (src-file + sink-file)
    #[command(name = "file", visible_alias = "文件")]
    File(StatSinkArgs),
    /// 统计启用文件源的输入行数 | Source files
    #[command(name = "src-file", visible_alias = "源文件")]
    SrcFile(StatSrcArgs),
    /// 统计文件型 sink 的输出行数 | Sink files
    #[command(name = "sink-file", visible_aliases = ["sink文件", "汇文件"])]
    SinkFile(StatSinkArgs),
}

#[derive(Subcommand, Debug, Clone)]
#[command(name = "validate")]
pub enum ValidateCmd {
    /// 按 expect 对文件型 sink 做比例/区间校验 | Validate sink files by expect
    #[command(name = "sink-file", visible_aliases = ["sink文件", "汇文件"])]
    SinkFile(ValidateSinkArgs),
}

#[derive(Subcommand, Debug)]
#[command(
    name = "rescue",
    about = "Rescue 数据管理工具 | Rescue data management tools"
)]
pub enum RescueCmd {
    /// 统计 rescue 目录中的数据 | Statistics of rescue directory data
    #[command(
        name = "stat",
        visible_alias = "统计",
        about = "统计 rescue 目录中的数据 | Statistics of rescue directory data"
    )]
    Stat(RescueStatArgs),
}

#[derive(Args, Debug, Clone, Default)]
pub struct RescueStatArgs {
    /// 工作目录 | Work directory
    #[clap(
        short,
        long,
        default_value = DEFAULT_WORK_ROOT,
        visible_alias = "工作目录",
        help = "工作目录 | Work directory"
    )]
    pub work_root: String,

    /// Rescue 目录路径（相对于工作目录或绝对路径）| Rescue directory path
    #[clap(
        short,
        long,
        default_value = "./data/rescue",
        visible_alias = "rescue路径",
        help = "Rescue 目录路径 | Rescue directory path"
    )]
    pub rescue_path: String,

    /// 显示文件详情 | Show file details
    #[clap(
        short = 'd',
        long = "detail",
        default_value_t = false,
        visible_alias = "详情",
        help = "显示文件详情 | Show file details"
    )]
    pub detail: bool,

    /// JSON 输出 | JSON output
    #[clap(
        long = "json",
        default_value_t = false,
        visible_alias = "输出JSON",
        help = "JSON 输出 | JSON output"
    )]
    pub json: bool,

    /// CSV 输出 | CSV output
    #[clap(
        long = "csv",
        default_value_t = false,
        visible_alias = "输出CSV",
        help = "CSV 输出 | CSV output"
    )]
    pub csv: bool,
}

#[derive(Subcommand, Debug)]
#[command(
    name = "data",
    about = "数据管理工具：清理、统计、验证 | Data management tools: cleanup, statistics, validation"
)]
pub enum DataCmd {
    /// 清理本地输出数据文件 | Clean local output data files
    #[command(
        name = "clean",
        visible_alias = "清理",
        about = "清理本地输出数据文件 | Clean local output data files"
    )]
    Clean(DataArgs),

    /// 检查数据源连通性和配置 | Check data source connectivity and configuration
    #[command(
        name = "check",
        visible_alias = "检查",
        about = "检查数据源连通性和配置 | Check data source connectivity and configuration"
    )]
    Check(DataArgs),

    /// 统计数据量和处理性能 | Statistics of data volume and processing performance
    #[command(
        name = "stat",
        about = "统计数据量和处理性能 | Statistics of data volume and processing performance"
    )]
    Stat(DataStatArgs),

    /// 验证数据分布和比例 | Validate data distribution and proportions
    #[command(
        name = "validate",
        about = "验证数据分布和比例 | Validate data distribution and proportions"
    )]
    Validate(DataValidateArgs),
}

#[derive(Subcommand, Debug)]
#[command(name = "sources")]
pub enum SourcesCmd {
    /// List source connectors and references (connectors/source.d)
    #[command(name = "list")]
    List(SourcesCommonArgs),
}

#[derive(Args, Debug, Clone)]
pub struct SourcesCommonArgs {
    /// 工作目录 | Work root
    #[clap(short, long, default_value = DEFAULT_WORK_ROOT, visible_alias = "工作目录")]
    pub work_root: String,
    /// JSON 输出 | JSON output
    #[clap(long = "json", default_value = "false", visible_alias = "输出JSON")]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct SourcesRouteArgs {
    #[clap(flatten)]
    pub common: CommonFiltArgs,
}

#[derive(Args, Debug, Clone)]
pub struct SinksCommonArgs {
    /// 工作目录 | Work root
    #[clap(short, long, default_value = DEFAULT_WORK_ROOT, visible_alias = "工作目录")]
    pub work_root: String,
    /// JSON 输出 | JSON output
    #[clap(long = "json", default_value = "false", visible_alias = "输出JSON")]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct SinksRouteArgs {
    #[clap(flatten)]
    pub common: CommonFiltArgs,
}

#[derive(Args, Debug, Clone, Default)]
pub struct CommonFiltArgs {
    /// 工作目录 | Work root
    #[clap(short, long, default_value = DEFAULT_WORK_ROOT, visible_alias = "工作目录")]
    pub work_root: String,
    /// 过滤组（可重复）| Filter groups (repeatable)
    #[clap(long = "group", visible_alias = "组")]
    pub group_names: Vec<String>,
    /// 过滤 sink（可重复）| Filter sinks (repeatable)
    #[clap(long = "sink", visible_alias = "汇")]
    pub sink_names: Vec<String>,
    /// 路径包含 | Path contains
    #[clap(long = "path-like", visible_alias = "路径包含")]
    pub path_like: Option<String>,
    /// JSON 输出 | JSON output
    #[clap(long = "json", default_value = "false", visible_alias = "输出JSON")]
    pub json: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct DataArgs {
    /// 本地模式（仅清理本地文件）| Local mode
    #[clap(long, default_value = "true", visible_alias = "本地模式")]
    pub local: bool,
    /// 工作目录 | Work root
    #[clap(short, long, default_value = DEFAULT_WORK_ROOT, visible_alias = "工作目录")]
    pub work_root: String,
}

#[derive(Args, Debug, Clone, Default)]
pub struct DataStatArgs {
    #[clap(flatten)]
    pub common: CommonFiltArgs,
    /// 子命令：file/src-file/sink-file；缺省使用 file
    #[command(subcommand)]
    pub command: Option<StatCmd>,
}

#[derive(Args, Debug, Clone, Default)]
pub struct DataValidateArgs {
    /// 工作目录 | Work root
    #[clap(short, long, default_value = DEFAULT_WORK_ROOT, visible_alias = "工作目录")]
    pub work_root: String,
    /// 显式指定总输入条数（缺省依赖源统计）| Override total input count
    #[clap(long = "input-cnt", visible_alias = "输入条数")]
    pub input_cnt: Option<u64>,
}

#[derive(Args, Debug, Clone, Default)]
pub struct StatSrcArgs {
    #[clap(flatten)]
    pub common: CommonFiltArgs,
}

#[derive(Args, Debug, Clone, Default)]
pub struct StatSinkArgs {
    #[clap(flatten)]
    pub common: CommonFiltArgs,
}

#[derive(Args, Debug, Clone, Default)]
pub struct ValidateSinkArgs {
    #[clap(flatten)]
    pub common: CommonFiltArgs,
    /// 显式指定总输入条数 | Specify total input count
    #[clap(long = "input-cnt", visible_alias = "输入条数")]
    pub input_cnt: Option<u64>,
    /// 运行期统计 JSON | Stats JSON file
    #[clap(long = "stats-file", visible_alias = "统计文件")]
    pub stats_file: Option<String>,
    /// 显示详细信息 | Verbose
    #[clap(short = 'v', long = "verbose", visible_alias = "详细", action)]
    pub verbose: bool,
}

#[derive(Args, Debug)]
#[command(name = "check")]
pub struct ChkArgs {
    /// 检查项（示例：shm）| Check item
    #[clap(short, long, default_value = "shm", visible_alias = "项目")]
    pub item: String,
    /// 工作目录 | Work root
    #[clap(short, long, default_value = ".", visible_alias = "工作目录")]
    pub work_root: String,
}

#[derive(Args, Debug, Clone)]
#[command(name = "parse")]
pub struct ParseArgs {
    /// 输入文件路径 | Input file path
    #[clap(short, long, visible_alias = "输入路径")]
    pub in_path: Option<String>,
    #[clap(short = 'R', long, visible_alias = "规则文件")]
    pub rule_file: Option<String>,
    /// JSON 输出 | JSON output
    #[clap(long = "json", default_value = "false", visible_alias = "输出JSON")]
    pub json: bool,
    /// 静默模式 | Quiet output
    #[clap(short = 'q', long = "quiet", action, visible_alias = "静默")]
    pub quiet: bool,
}

#[derive(Args, Debug)]
#[command(name = "analyse")]
pub struct AnalyseArgs {
    /// 工作目录 | Work root
    #[clap(short, long, default_value = DEFAULT_WORK_ROOT, visible_alias = "工作目录")]
    pub work_root: String,
    /// 样本文件路径 | Sample file path
    #[clap(short, long, visible_alias = "输入路径")]
    pub in_path: Option<String>,
    /// 输出文件路径 | Output file path
    #[clap(short, long, visible_alias = "输出路径")]
    pub out_path: Option<String>,
    /// 模式（i 交互）| Mode (i interactive)
    #[clap(short, long, default_value = DEFAULT_ANALYSE_MODE, visible_alias = "模式")]
    pub mode: String,
    /// 规则表达式 | Rule expression
    #[clap(short, long, visible_alias = "规则")]
    pub rule: Option<String>,
    /// 最大行数 | Max lines
    #[clap(short = 'n', long, default_value = DEFAULT_ANALYSE_LINE_MAX, visible_alias = "最大行数")]
    pub line_max: Option<usize>,
    /// 规则文件 | Rule file
    #[clap(short = 'R', long, visible_alias = "规则文件")]
    pub rule_file: Option<String>,
    /// 检查强度 | Check level
    #[clap(short = 's', long, default_value = "2", visible_alias = "检查强度")]
    pub check: usize,
    /// JSON 输出 | JSON output
    #[clap(long = "json", default_value = "false", visible_alias = "输出JSON")]
    pub json: bool,
    /// 知识库路径 | Knowledge path
    #[clap(short = 'k', long, visible_alias = "知识库路径")]
    pub knowledge_path: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{ProjectInitArgs, Wpadm, WpadmCli};
    use clap::Parser;

    fn parse_init(args: &[&str]) -> ProjectInitArgs {
        let cli = WpadmCli::try_parse_from(args).expect("parse cli");
        match cli.cmd {
            Wpadm::Init(args) => args,
            _ => panic!("expected init command"),
        }
    }

    #[test]
    fn init_accepts_repo_as_primary_remote_arg() {
        let args = parse_init(&["wpadm", "init", "--repo", "https://example.com/repo.git"]);
        assert_eq!(args.repo.as_deref(), Some("https://example.com/repo.git"));
        assert_eq!(args.mode, None);
    }

    #[test]
    fn init_accepts_seed_and_repo_together() {
        let args = parse_init(&[
            "wpadm",
            "init",
            "--work-root",
            "/data",
            "--seed",
            "/seed",
            "--repo",
            "https://example.com/repo.git",
        ]);
        assert_eq!(args.work_root, "/data");
        assert_eq!(args.seed.as_deref(), Some("/seed"));
        assert_eq!(args.repo.as_deref(), Some("https://example.com/repo.git"));
        assert_eq!(args.mode, None);
    }

    #[test]
    fn init_rejects_seed_and_mode_together() {
        let err = match WpadmCli::try_parse_from([
            "wpadm", "init", "--seed", "/seed", "--mode", "full",
        ]) {
            Ok(_) => panic!("seed and mode should conflict"),
            Err(err) => err,
        };
        let text = err.to_string();
        assert!(text.contains("--seed"));
        assert!(text.contains("--mode"));
    }

    #[test]
    fn init_rejects_repo_and_mode_together() {
        let err = match WpadmCli::try_parse_from([
            "wpadm",
            "init",
            "--repo",
            "https://example.com/repo.git",
            "--mode",
            "full",
        ]) {
            Ok(_) => panic!("repo and mode should conflict"),
            Err(err) => err,
        };
        let text = err.to_string();
        assert!(text.contains("--repo"));
        assert!(text.contains("--mode"));
    }

    #[test]
    fn init_rejects_removed_remote_arg() {
        let err = match WpadmCli::try_parse_from([
            "wpadm",
            "init",
            "--remote",
            "https://example.com/repo.git",
        ]) {
            Ok(_) => panic!("--remote should be rejected"),
            Err(err) => err,
        };
        let text = err.to_string();
        assert!(text.contains("--remote"));
    }

    #[test]
    fn init_rejects_version_without_repo() {
        let err = match WpadmCli::try_parse_from(["wpadm", "init", "--version", "1.4.2"]) {
            Ok(_) => panic!("version should require repo"),
            Err(err) => err,
        };
        let text = err.to_string();
        assert!(text.contains("--version"));
        assert!(text.contains("--repo"));
    }
}
