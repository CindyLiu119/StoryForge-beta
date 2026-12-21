#![allow(non_snake_case)]

//! 事件模型。
//!
//! 运行时直接内联 / 借用关系,不用链接 ID:
//! - `Next`(后继)—— `Arc<Event>`:共享,不复制;
//! - `Last`(前驱)—— `Weak<Event>`:借用,避免 Arc 循环 / 内存泄漏;
//! - 实体 / 地点 / 分支 —— `Arc<...>` 直链。
//!
//! 落盘时由 `NormalEvent::ToRecord` 把直链退化成各类 Id。

use std::sync::{Arc, Weak};

use crate::model::TimePoint;

use super::entity::{Change, Entity};
use super::graph::Branch;
use super::id::{EventId, PositionId};
use super::space::Place;
use super::store::{EventRecord, ParticipantRecord};

/// 事件状态(对应三层生成的落点)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventStatus {
    /// 草稿
    Draft,
    /// 候选
    Candidate,
    /// 正史(已采纳)
    Canon,
    /// 已拒绝
    Rejected,
}

/// 生成来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GenerationSource {
    /// 用户直接编辑
    User,
    /// 角色代理生成
    Actor,
    /// 导演层生成
    Director,
    /// 快速编辑
    QuickEdit,
}

/// 可能的事件类型(可扩展:普通事件、场景事件等)。
#[derive(Debug, Clone)]
pub enum Event {
    /// 事件链形态
    EventChan(EventChan),
    /// 普通事件节点
    NormalEvent(NormalEvent),
}

impl Event {
    /// 取事件 ID(仅身份 / 回写用);链形态没有单一 ID。
    pub fn Id(&self) -> Option<EventId> {
        match self {
            Event::NormalEvent(e) => Some(e.Id),
            Event::EventChan(_) => None,
        }
    }
}

/// 事件参与者:直链实体 + 本事件对该实体的状态变更(追加 / 移除)。
#[derive(Debug, Clone)]
pub struct Participant {
    /// 直接链接实体(共享,不用 ID)。
    pub Entity: Arc<Entity>,
    /// 本事件对该实体的状态变更。
    pub Changes: Vec<Change>,
}

impl Participant {
    /// 参与者 -> 存储:实体直链退化成 `EntityId`。
    pub fn ToRecord(&self) -> ParticipantRecord {
        ParticipantRecord {
            Entity: self.Entity.Id,
            Changes: self.Changes.clone(),
        }
    }
}

/// 普通事件节点(运行时)。
#[derive(Debug, Clone)]
pub struct NormalEvent {
    /// 身份标识(用于回写存储;链接不靠它)。
    pub Id: EventId,
    /// 标题。
    pub Title: String,
    /// 事件提炼 / 简述,用于初级检索(RAG 快速召回)。
    pub Summary: String,
    /// 事件详细描述。
    pub Details: String,
    /// 参与者
    pub Participants: Vec<Participant>,
    /// 发生地点
    pub Location: Option<Arc<Place>>,
    /// 何时发生。
    pub Time: Option<TimePoint>,
    /// 生成来源。
    pub Source: GenerationSource,
    /// 事件状态。
    pub Status: EventStatus,
    /// 后继事件(共享,不复制;可多分支)。
    pub Next: Vec<Arc<Event>>,
    /// 前驱事件(借用;避免循环)。
    pub Last: Vec<Weak<Event>>,
    /// 锚定的会话位置 ID(被抛弃时裁掉其后的后缀)。
    pub Position: Option<PositionId>,
    /// 所属分支。
    pub Branch: Option<Arc<Branch>>,
}

impl NormalEvent {
    /// 运行时事件 -> 存储事件(直链 -> Id)。
    pub fn ToRecord(&self) -> EventRecord {
        EventRecord {
            Id: self.Id,
            Title: self.Title.clone(),
            Summary: self.Summary.clone(),
            Details: self.Details.clone(),
            Participants: self.Participants.iter().map(|p| p.ToRecord()).collect(),
            Location: self.Location.as_ref().map(|l| l.Id),
            Time: self.Time.clone(),
            Source: self.Source,
            Status: self.Status,
            Next: self.Next.iter().filter_map(|x| x.Id()).collect(),
            Last: self
                .Last
                .iter()
                .filter_map(|w| w.upgrade())
                .filter_map(|x| x.Id())
                .collect(),
            Position: self.Position,
            Branch: self.Branch.as_ref().map(|b| b.Id),
        }
    }
}

/// 事件链:根 + 子链(预留的树形组织方式)。
#[derive(Debug, Clone, Default)]
pub struct EventChan {
    /// 父事件
    pub Root: Option<Arc<Event>>,
    /// 子链
    pub Sub: Vec<EventChan>,
    /// 最底层的事件
    pub Event: Vec<NormalEvent>,
}
