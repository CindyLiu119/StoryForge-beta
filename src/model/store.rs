#![allow(non_snake_case)]

//! 存储 DTO(可序列化)。
//!
//! 运行时模型用 `Arc` / `Weak` 直链,不能直接落盘;
//! 这里用带 Id 的扁平结构表示落盘格式,供 CRUD / 持久化使用。
//! 运行时与 DTO 的互转由各模型的 `ToRecord` / `Chapter::FromRecord` 完成。

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::background::{Setting, TimeType, WorldRule};
use super::entity::{Change, EntityType, Status};
use super::event::{EventStatus, GenerationSource};
use super::id::{BranchId, EntityId, EventId, PlaceId, PositionId, ProjectId, ChapterId};
use super::time::TimePoint;

/// 一个章节的存储形态(单文件汇总用)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterRecord {
    /// 章节 ID。
    pub Id: ChapterId,
    /// 标题。
    pub Title: String,
    /// 背景:时间类型。
    #[serde(default)]
    pub TimeTypes: Vec<TimeType>,
    /// 背景:世界规则。
    #[serde(default)]
    pub Rules: Vec<WorldRule>,
    /// 背景:通用设定条目。
    #[serde(default)]
    pub Settings: Vec<Setting>,
    /// 地点。
    #[serde(default)]
    pub Places: Vec<PlaceRecord>,
    /// 实体。
    #[serde(default)]
    pub Entities: Vec<EntityRecord>,
    /// 事件。
    #[serde(default)]
    pub Events: Vec<EventRecord>,
    /// 分支。
    #[serde(default)]
    pub Branches: Vec<BranchRecord>,
}

impl ChapterRecord {
    /// 新建一个空记录。
    pub fn New(title: impl Into<String>) -> Self {
        Self {
            Id: ChapterId::New(),
            Title: title.into(),
            TimeTypes: Vec::new(),
            Rules: Vec::new(),
            Settings: Vec::new(),
            Places: Vec::new(),
            Entities: Vec::new(),
            Events: Vec::new(),
            Branches: Vec::new(),
        }
    }
}

/// 工程内一个章节(回)的引用与排序信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterRef {
    /// 章节 ID。
    pub Id: ChapterId,
    /// 标题(便于不打开子目录时展示)。
    #[serde(default)]
    pub Title: String,
    /// 在工程中的顺序(从 0 开始)。
    #[serde(default)]
    pub Order: u32,
}

/// 工程的存储形态(单独存成 `project.json`)。
/// 只记录元信息与章节引用;各章节正文由 `Chapter::Save` 分别落盘。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRecord {
    /// 工程 ID。
    pub Id: ProjectId,
    /// 标题。
    pub Title: String,
    /// 简介。
    #[serde(default)]
    pub Description: String,
    /// 章节(回)引用集合。
    #[serde(default)]
    pub Chapters: Vec<ChapterRef>,
    /// 创建时间(Unix 时间戳,秒)。
    #[serde(default)]
    pub CreatTime: u64,
    /// 上次更新时间(Unix 时间戳,秒)。
    #[serde(default)]
    pub UpdateTime: u64,
}

impl ProjectRecord {
    /// 新建一个空工程记录。
    pub fn New(title: impl Into<String>) -> Self {
        Self {
            Id: ProjectId::New(),
            Title: title.into(),
            Description: String::new(),
            Chapters: Vec::new(),
            CreatTime: 0,
            UpdateTime: 0,
        }
    }
}

/// 章节元信息 + 背景(单独存成 `chapter.json`)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterMetaRecord {
    /// 章节 ID。
    pub Id: ChapterId,
    /// 标题。
    pub Title: String,
    /// 背景:时间类型。
    #[serde(default)]
    pub TimeTypes: Vec<TimeType>,
    /// 背景:世界规则。
    #[serde(default)]
    pub Rules: Vec<WorldRule>,
    /// 背景:通用设定条目。
    #[serde(default)]
    pub Settings: Vec<Setting>,
}

/// 地点连接的存储形态(目标用 Id;起点隐含在所属 `PlaceRecord` 中)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceLinkRecord {
    /// 目标地点 ID。
    pub To: PlaceId,
    /// 边的类型 / 注释。
    #[serde(default)]
    pub Kind: String,
    /// 边的补充说明。
    #[serde(default)]
    pub Details: String,
}

/// 地点的存储形态(连接目标用 Id)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceRecord {
    /// 地点 ID。
    pub Id: PlaceId,
    /// 名字。
    pub Name: String,
    /// 详情。
    #[serde(default)]
    pub Details: String,
    /// 按维度命名的坐标。
    #[serde(default)]
    pub Coordinates: HashMap<String, String>,
    /// 连接边。
    #[serde(default)]
    pub Links: Vec<PlaceLinkRecord>,
}

/// 实体的存储形态(关系用 Id 表示)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRecord {
    /// 实体 ID。
    pub Id: EntityId,
    /// 名字。
    pub Name: String,
    /// 实体类型。
    #[serde(default)]
    pub EntityType: EntityType,
    /// 简介。
    #[serde(default)]
    pub Description: String,
    /// 已知信息 / 详情。
    #[serde(default)]
    pub Knowledge: Vec<String>,
    /// 与其他实体的关系。
    #[serde(default)]
    pub Relations: Vec<RelationRecord>,
    /// 初始状态基线。
    #[serde(default)]
    pub Base: Status,
}

impl EntityRecord {
    /// 新建一个实体记录。
    pub fn New(name: impl Into<String>, entity_type: EntityType) -> Self {
        Self {
            Id: EntityId::New(),
            Name: name.into(),
            EntityType: entity_type,
            Description: String::new(),
            Knowledge: Vec::new(),
            Relations: Vec::new(),
            Base: Status::default(),
        }
    }
}

/// 实体关系
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationRecord {
    /// 目标实体 ID。
    pub To: EntityId,
    /// 关系类型。(用于检索)
    pub Kind: String,
    /// 关系详情。
    #[serde(default)]
    pub Details: String,
}

/// 事件参与者的存储形态。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticipantRecord {
    /// 参与者实体 ID。
    pub Entity: EntityId,
    /// 本事件对该实体的状态变更。
    #[serde(default)]
    pub Changes: Vec<Change>,
}

/// 事件的存储形态(链接用 Id)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRecord {
    /// 事件 ID。
    pub Id: EventId,
    /// 标题。
    pub Title: String,
    /// 简述(用于检索)。
    #[serde(default)]
    pub Summary: String,
    /// 详细描述。
    #[serde(default)]
    pub Details: String,
    /// 参与者。
    #[serde(default)]
    pub Participants: Vec<ParticipantRecord>,
    /// 发生地点 ID。
    #[serde(default)]
    pub Location: Option<PlaceId>,
    /// 发生时间。
    #[serde(default)]
    pub Time: Option<TimePoint>,
    /// 生成来源。
    pub Source: GenerationSource,
    /// 事件状态。
    pub Status: EventStatus,
    /// 后继事件 ID。
    #[serde(default)]
    pub Next: Vec<EventId>,
    /// 前驱事件 ID。
    #[serde(default)]
    pub Last: Vec<EventId>,
    /// 锚定的会话位置 ID。
    #[serde(default)]
    pub Position: Option<PositionId>,
    /// 所属分支 ID。
    #[serde(default)]
    pub Branch: Option<BranchId>,
}

/// 分支的存储形态。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchRecord {
    /// 分支 ID。
    pub Id: BranchId,
    /// 分支名。
    pub Name: String,
    /// 父分支 ID。
    #[serde(default)]
    pub Parent: Option<BranchId>,
    /// 分叉锚点事件 ID。
    #[serde(default)]
    pub Anchor: Option<EventId>,
    /// 当前链头事件 ID。
    #[serde(default)]
    pub Head: Option<EventId>,
}
