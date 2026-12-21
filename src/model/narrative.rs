#![allow(non_snake_case)]

//! 图 → 线 的叙事选择(后期渲染阶段使用,目前占位)。
//!
//! 事件图描述“发生了什么”;这里的策略决定“怎么讲”:顺序、视角、详略与节奏。

use serde::{Deserialize, Serialize};

/// 叙述顺序。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStrategy {
    /// 顺叙
    Chronological,
    /// 倒叙
    Reverse,
    /// 插叙 / 中途起笔
    InMediasRes,
    /// 双线 / 多线并行
    Parallel,
}

/// 视角。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PovStrategy {
    /// 全知
    Omniscient,
    /// 限知
    Limited,
    /// 多视角切换
    MultiPov,
}

/// 详略。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DetailPolicy {
    /// 展开为场景
    Scene,
    /// 概要带过
    Summary,
    /// 直接省略
    Ellipsis,
}

/// 节奏。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PacingPolicy {
    /// 慢
    Slow,
    /// 正常
    Normal,
    /// 快
    Fast,
    /// 留白
    Breath,
}

/// 一次“从图到线”的叙事方案。
//TODO:改为默认深度优先的遍历事件链,组织成串的叙事.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct NarrativePlan {
    /// 叙述顺序。
    pub Order: OrderStrategy,
    /// 视角。
    pub Pov: PovStrategy,
    /// 详略。
    pub Detail: DetailPolicy,

    /// 信息释放策略(自由文本,后续可结构化)。
    #[serde(default)]
    pub InfoRelease: Vec<String>,
}

impl Default for NarrativePlan {
    fn default() -> Self {
        Self {
            Order: OrderStrategy::Chronological,
            Pov: PovStrategy::Limited,
            Detail: DetailPolicy::Scene,
            InfoRelease: Vec::new(),
        }
    }
}
