//! 分发与上报配置：全部在编译期确定，运行时不读环境变量。
//!
//! 默认值与上游一致。自建构建只需要设置编译期环境变量：
//!
//! - `KWIKPASTE_DIST_REPO=owner/repo`：更新清单与扩展目录都从这个仓库的 Releases 取；
//! - `KWIKPASTE_TELEMETRY`：**不设置**就不会向 paste.fastthree.com 发送使用统计、
//!   不会拉取公告或上报公告事件，反馈也不会离开本机。
//!
//! `KWIKPASTE_DIST_URL`（关于页链接）和 `KWIKPASTE_SYNC_OFFICIAL_URL`（远程同步的官方地址）
//! 分别由 `preferences/text.rs` 与 `sync/remote/client.rs` 处理。全部由 `fork-release.yml` 设置，
//! 跟进上游用 `fork-sync.yml`。

/// 允许使用统计、公告（拉取与事件上报）以及反馈上传。
pub(crate) const TELEMETRY: bool = option_env!("KWIKPASTE_TELEMETRY").is_some();

/// 分发仓库，`owner/repo` 形式。
pub(crate) const REPO: &str = match option_env!("KWIKPASTE_DIST_REPO") {
    Some(repo) => repo,
    None => "ManSanDADADA/KwikPaste",
};

/// 应用更新清单的 release 标签与资产名。
pub(crate) const UPDATE_TAG: &str = "channel-v2-stable";
pub(crate) const UPDATE_ASSET: &str = "latest-v2.json";

/// 扩展目录与安装包所在的 release 标签；只有发布构建会读它，debug 构建只读本机目录。
#[cfg(not(debug_assertions))]
pub(crate) const EXTENSION_TAG: &str = "channel-ext";
