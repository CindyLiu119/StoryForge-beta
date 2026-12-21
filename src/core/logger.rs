#![allow(non_snake_case)]

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

/// 日志配置(Go 风格:导出字段 PascalCase,YAML 用小写键)。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Log {
    /// 记录的最低等级,如 info / debug / warn。
    #[serde(rename = "min_level")]
    pub MinLevel: String,
    /// 日志文件夹。
    #[serde(rename = "dir")]
    pub Dir: PathBuf,
    /// 是否在错误时发送通知(预留)。
    #[serde(rename = "notify_on_error")]
    pub NotifyOnError: bool,
    /// 清理 > n 天的日志;None 表示不清理。
    #[serde(rename = "retention_days", skip_serializing_if = "Option::is_none")]
    pub RetentionDays: Option<u64>,
}

impl Default for Log {
    fn default() -> Self {
        Self {
            MinLevel: "info".to_string(),
            Dir: PathBuf::from("log"),
            NotifyOnError: false,
            RetentionDays: None,
        }
    }
}

/// 日志器:持有配置与非阻塞写入守卫。
///
/// 结构体存活期间日志正常写入;drop 时守卫自动 flush。
pub struct Logger {
    Log: Log,
    /// 非阻塞写入守卫,drop 时自动 flush;本身无需访问。
    #[allow(dead_code)]
    _guard: WorkerGuard,
}

impl Logger {
    /// 按配置初始化日志:按天切分写入配置目录,同时输出到控制台。
    pub fn New(log: Log) -> Self {
        // 按 retention_days 清理旧日志
        if let Some(days) = log.RetentionDays {
            CleanupOldLogs(&log.Dir, days);
        }

        // 按天滚动:<dir>/YYYY-MM-DD.log
        let file_appender = RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_suffix("log")
            .build(&log.Dir)
            .expect("failed to init rolling log appender");

        let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

        // 优先用 RUST_LOG 环境变量,否则用配置里的 min_level
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            EnvFilter::try_new(&log.MinLevel).unwrap_or_else(|_| EnvFilter::new("info"))
        });

        tracing_subscriber::registry()
            .with(filter)
            // 控制台输出(带颜色)
            .with(tracing_subscriber::fmt::layer().with_writer(std::io::stdout))
            // 文件输出(不带颜色,附带文件与行号,便于排查)
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(non_blocking)
                    .with_ansi(false)
                    .with_file(true)
                    .with_line_number(true),
            )
            .init();

        Self {
            Log: log,
            _guard: guard,
        }
    }

    /// 返回该日志器使用的配置。
    pub fn Config(&self) -> &Log {
        &self.Log
    }
}

/// 只保留最近 `days` 个按天日志文件(YYYY-MM-DD.log),删除更早的。
fn CleanupOldLogs(dir: &Path, days: u64) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    let mut dates: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            let stem = name.strip_suffix(".log")?;
            let is_date = stem.len() == 10
                && stem.chars().enumerate().all(|(i, c)| match i {
                    4 | 7 => c == '-',
                    _ => c.is_ascii_digit(),
                });
            is_date.then(|| stem.to_string())
        })
        .collect();

    if dates.len() as u64 <= days {
        return;
    }

    dates.sort();
    let remove_count = dates.len() - days as usize;
    for stem in &dates[..remove_count] {
        let _ = std::fs::remove_file(dir.join(format!("{stem}.log")));
    }
}
