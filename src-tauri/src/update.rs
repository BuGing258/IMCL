//! 检查启动器新版本：看 GitHub 上最新的 Release，只负责提示，不自动下载安装。
//!
//! 不用 GitHub API：没登录时每个 IP 每小时只能调 60 次，国内宽带很多人共用一个出口 IP，很容易被限流（403）。
//! 改成看网页 releases/latest 跳转到哪：跳到 /releases/tag/v1.5.3 就是最新版本，
//! 还没发过 Release 时跳到 /releases。

use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::sync::OnceLock;
use std::time::Duration;

const LATEST: &str = "https://github.com/BuGing258/IMCL/releases/latest";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    /// 新版本号（去掉了开头的 v）
    pub version: String,
    /// Release 页面，下载安装包的地方
    pub url: String,
}

/// 跳转地址里的版本标签：.../releases/tag/v1.5.3 → v1.5.3；没有（还没发过 Release）时为 None
fn tag_of(location: &str) -> Option<&str> {
    let tag = location.split("/releases/tag/").nth(1)?.split(['?', '#']).next()?;
    (!tag.is_empty()).then_some(tag)
}

/// 1.5.10 这种按数字逐段比，认不出的段当 0
fn parse(v: &str) -> Vec<u64> {
    let mut n: Vec<u64> = v.trim().trim_start_matches(['v', 'V']).split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect();
    n.resize(3, 0);
    n
}

fn newer(latest: &str, current: &str) -> bool {
    parse(latest) > parse(current)
}

/// 有比当前新的版本就返回它；没有新版本、或者仓库还没发过 Release 时返回 None
pub async fn check() -> Result<Option<Update>> {
    // 不自动跟随跳转，才能拿到跳转地址
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    let client = CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(concat!("IMCL/", env!("CARGO_PKG_VERSION")))
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(15))
            .build()
            .expect("无法创建 HTTP 客户端")
    });
    // 国内连 GitHub 时不时连不上，失败了再试一次
    let res = match client.get(LATEST).send().await {
        Ok(r) => r,
        Err(_) => client.get(LATEST).send().await.context("连不上 GitHub")?,
    };
    if !res.status().is_redirection() {
        bail!("GitHub 返回 {}", res.status());
    }
    let location = res.headers().get(reqwest::header::LOCATION).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let Some(tag) = tag_of(location) else { return Ok(None) };
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    let url = format!("https://github.com/BuGing258/IMCL/releases/tag/{tag}");
    Ok(newer(&version, env!("CARGO_PKG_VERSION")).then_some(Update { version, url }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(newer("1.5.3", "1.5.2"));
        assert!(newer("v1.6.0", "1.5.2"));
        assert!(newer("1.5.10", "1.5.9"));
        assert!(newer("2.0", "1.9.9"));
        assert!(!newer("1.5.2", "1.5.2"));
        assert!(!newer("v1.5.1", "1.5.2"));
        assert!(!newer("1.4.10", "1.5.0"));
        assert!(!newer("1.5", "1.5.0"));
    }

    #[test]
    fn reads_tag_from_redirect() {
        assert_eq!(tag_of("https://github.com/BuGing258/IMCL/releases/tag/v1.5.3"), Some("v1.5.3"));
        assert_eq!(tag_of("https://github.com/BuGing258/IMCL/releases/tag/1.6.0?x=1"), Some("1.6.0"));
        assert_eq!(tag_of("https://github.com/BuGing258/IMCL/releases"), None);
        assert_eq!(tag_of(""), None);
    }

    /// 联网测试：真去 GitHub 查一次（还没发过 Release 时应该是 Ok(None)）
    #[tokio::test]
    #[ignore]
    async fn check_live() {
        let r = check().await;
        println!("{:#}", r.as_ref().map(|u| format!("{u:?}")).unwrap_or_else(|e| format!("{e:#}")));
        assert!(r.is_ok(), "{r:?}");
    }
}
