#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};

/// 服务监听配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Server {
    /// 监听 IP。
    #[serde(rename = "host")]
    pub Host: String,
    /// 监听端口。
    #[serde(rename = "port")]
    pub Port: u16,
}

impl Default for Server {
    /// 默认监听 127.0.0.1:8080。
    fn default() -> Self {
        Self {
            Host: "127.0.0.1".to_string(),
            Port: 8080,
        }
    }
}

impl Server {
    /// 返回"host:port"格式字符串。
    pub fn Addr(&self) -> String {
        format!("{}:{}", self.Host, self.Port)
    }
}
