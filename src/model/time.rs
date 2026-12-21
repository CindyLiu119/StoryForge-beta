#![allow(non_snake_case)]

//! 时间模型(按你的设计):
//! - `TimeType`:时间描述单位/类型,属于背景设定(如 "三天"、"一个时辰"、"年号纪年");
//! - `TimeRecord`:某个时间类型下的对应记录;
//! - `TimePoint`:多种时间类型并行描述同一个时间点。
//!
//! 不写死时分秒,保持灵活。

use serde::{Deserialize, Serialize};

use super::background::TimeType;


/// 一条时间记录:某个时间类型下的对应值。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRecord {
    /// 时间类型(结构化,自带定义与描述,可追溯到背景设定)。
    pub Kind: TimeType,
    /// 对应记录,如 "2026-11-08" / "太元三年春" / "三天后"。
    pub Value: String,
}

/// 时间点:多种时间类型并行描述同一个时间点。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TimePoint {
    /// 各时间类型下的记录(同一时刻可多种历法并存)。
    pub Records: Vec<TimeRecord>,
}

impl TimePoint {
    pub fn New() -> Self {
        Self::default()
    }

    /// 追加一种时间类型的记录(链式)。
    pub fn With(mut self, kind: impl Into<TimeType>, value: impl Into<String>) -> Self {
        self.Records.push(TimeRecord {
            Kind: kind.into(),
            Value: value.into(),
        });
        self
    }

    /// 按时间类型的描述取记录值。
    pub fn Get(&self, describe: &str) -> Option<&str> {
        self.Records
            .iter()
            .find(|r| r.Kind.Discribe.as_str() == describe)
            .map(|r| r.Value.as_str())
    }
}
