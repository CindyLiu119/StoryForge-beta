#![allow(non_snake_case)]
#![allow(unused_imports)]

//! 领域模型:世界观、人物、地点、时间、事件图、叙事选择。
//!
//! 模块划分:
//! - [`background`] 背景设定(时间类型 / 世界规则 / 通用设定);
//! - [`entity`]     实体(人物 / 物品 / 组织)与可叠加状态;
//! - [`event`]      事件节点与事件链;
//! - [`graph`]      分支 / 提交 / 版本仓库;
//! - [`space`]      地点与地点连接;
//! - [`time`]       多历法并行的时间点;
//! - [`narrative`]  图到线的叙事策略;
//! - [`store`]      可序列化的存储 DTO;
//! - [`chapter`]    章节(回)聚合根,负责运行时与存储互转;
//! - [`project`]    工程聚合根,多个章节(回)的集合。
//!
//! 约定:模型字段采用 Go 风格 PascalCase;JSON 键目前仍是 PascalCase。

pub mod background;
pub mod chapter;
pub mod entity;
pub mod event;
pub mod graph;
pub mod id;
pub mod narrative;
pub mod project;
pub mod space;
pub mod store;
pub mod time;

// 背景
pub use background::{Background, Setting, TimeType, WorldRule};
// 实体
pub use entity::{Change, Entity, EntityType, Relation, Status, Value};
// 事件
pub use event::{Event, EventChan, EventStatus, GenerationSource, NormalEvent, Participant};
// 分支 / 版本
pub use graph::{Branch, Chan, Commit};
// ID
pub use id::*;
// 叙事策略
pub use narrative::{DetailPolicy, NarrativePlan, OrderStrategy, PacingPolicy, PovStrategy};
// 空间
pub use space::{Place, PlaceLink};
// 聚合根
pub use chapter::Chapter;
pub use project::Project;
// 时间
pub use time::{TimePoint, TimeRecord};
