//! 背景设定。
//!
//! 背景层承载"世界观"这类相对稳定、用于检索与约束的资料:
//! - [`TimeType`]:时间描述单位 / 类型(年号、纪元、星历、"三天"…)
//! - [`WorldRule`]:世界规则(物理 / 魔法 / 社会等)
//! - [`Setting`]:通用设定条目(势力 / 历史 / 物品 / 文化 / 称谓…)
//! - [`Background`]:以上内容的聚合

use serde::{Deserialize, Serialize};

/// 时间描述单位 / 类型(背景设定的一部分)。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TimeType {
    /// 单位,如 "年" / "天" / "时辰"。
    pub Unit: String,
    /// 描述文本,如 "三天"、"一个时辰"、"年号纪年"。
    pub Discribe: String,
}

impl TimeType {
    /// 新建一个时间类型(只给描述)。
    pub fn New(describe: impl Into<String>) -> Self {
        Self {
            Unit: String::new(),
            Discribe: describe.into(),
        }
    }
}

impl From<&str> for TimeType {
    fn from(s: &str) -> Self {
        Self {
            Unit: String::new(),
            Discribe: s.to_string(),
        }
    }
}

impl From<String> for TimeType {
    fn from(s: String) -> Self {
        Self {
            Unit: String::new(),
            Discribe: s,
        }
    }
}

/// 世界规则(硬性约束:物理 / 魔法 / 社会规则等),可存入 RAG 供检索。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorldRule {
    /// 名称(可选)。
    #[serde(default)]
    pub Name: String,
    /// 分类(可选),如 "力量体系" / "社会制度"。
    #[serde(default)]
    pub Category: String,
    /// 规则正文。
    pub Rule: String,
}

impl WorldRule {
    /// 新建一条世界规则(只给正文)。
    pub fn New(rule: impl Into<String>) -> Self {
        Self {
            Name: String::new(),
            Category: String::new(),
            Rule: rule.into(),
        }
    }
}

/// 通用背景设定条目:势力、历史、物品、文化、习俗、称谓等。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Setting {
    /// 分类,如 "势力" / "历史" / "物品" / "文化"。
    pub Category: Vec<String>,
    /// 在该章节是否生效(新建时默认生效;旧数据缺省视为未生效)。
    #[serde(default)]
    pub IsAliveble: bool,
    /// 标题。
    pub Title: String,
    /// 用于快速检索的摘要。
    pub Summary: String,
    /// 正文内容。
    #[serde(default)]
    pub Content: String,
}

impl Setting {
    /// 新建一条设定(分类 / 标题 / 内容)。
    pub fn New(
        category: impl Into<String>,
        title: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            Category: vec![category.into()],
            IsAliveble: true,
            Title: title.into(),
            Summary: String::new(),
            Content: content.into(),
        }
    }
}

/// 背景设定聚合。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Background {
    /// 时间类型。
    #[serde(default)]
    pub TimeTypes: Vec<TimeType>,
    /// 世界规则。
    #[serde(default)]
    pub Rules: Vec<WorldRule>,
    /// 通用设定条目。
    #[serde(default)]
    pub Settings: Vec<Setting>,
}
