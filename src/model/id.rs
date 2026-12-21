#![allow(non_snake_case)]

//! 强类型 ID(ULID:时间有序、字符串友好、可排序)。
//!
//! 用 newtype 包住 `Ulid`,避免不同实体的 ID 混用;
//! 序列化为透明字符串(`#[serde(transparent)]`)。

use serde::{Deserialize, Serialize};
use ulid::Ulid;

/// 定义一个新的强类型 ID:
/// - `New()` 生成新 ULID;
/// - `Value()` 取出内部 ULID;
/// - `Default` / `Display` 方便构造与打印。
macro_rules! ID {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Ulid);

        impl $name {
            /// 生成一个新的 ID。
            pub fn New() -> Self {
                Self(Ulid::generate())
            }

            /// 取出内部 ULID。
            pub fn Value(&self) -> Ulid {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::New()
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

ID!(ProjectId, "工程 ID(多个章节的集合)");
ID!(ChapterId, "章节(回) ID");
ID!(EntityId, "实体 ID(人物 / 物品 / 组织等)");
ID!(PlaceId, "地点 ID");
ID!(EventId, "事件 ID");
ID!(CalendarId, "历法 ID");
ID!(BranchId, "故事分支 ID");
ID!(PositionId, "会话位置 ID(对应一条会话)");
ID!(SettingId, "设定条目 ID");
ID!(SessionId, "会话 ID");

/// 跨类型引用:指向故事内某个具名对象(替代裸字符串引用)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefId {
    /// 实体
    Entity(EntityId),
    /// 地点
    Place(PlaceId),
    /// 事件
    Event(EventId),
}
