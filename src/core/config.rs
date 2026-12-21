#![allow(non_snake_case)]

use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::core::{logger::Log, server::Server};

/// 核心配置结构体,描述运行时基本不会改动的配置变量。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(rename = "server")]
    pub Server: Server,
    #[serde(rename = "log")]
    pub Log: Log,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            Server: Server::default(),
            Log: Log::default(),
        }
    }
}

impl Config {
    /// 从 YAML 文件加载配置;文件不存在时返回默认配置。
    pub fn Load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();

        if !path.exists() {
            return Ok(Self::default());
        }

        let text = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;

        let config = serde_yaml::from_str(&text)
            .with_context(|| format!("failed to parse {}", path.display()))?;

        Ok(config)
    }

    /// 返回用于绑定的 "host:port" 字符串(委托给 Server.Addr)。
    pub fn Addr(&self) -> String {
        self.Server.Addr()
    }

    /// 将当前配置写入文件(覆盖已有文件)。
    pub fn Save(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let yaml = serde_yaml::to_string(self).context("failed to serialize config")?;
        std::fs::write(path, yaml)
            .with_context(|| format!("failed to write {}", path.display()))?;
        Ok(())
    }

    /// 将默认配置写入文件(用于初始化/复原)。
    /// 会覆盖已存在的文件,调用方需自行判断是否需要。
    pub fn WriteDefault(path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let yaml = serde_yaml::to_string(&Self::default())
            .context("failed to serialize default config")?;
        std::fs::write(path, yaml)
            .with_context(|| format!("failed to write {}", path.display()))?;
        Ok(())
    }
}
