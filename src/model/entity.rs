#![allow(non_snake_case)]

//! 实体:人物 / 物品 / 组织等及其状态上下文。
//!
//! 状态是一条可叠加的变更链:
//! 基线 `Status` + 沿事件链依次 apply 的 `Change`(追加 / 移除)。
//!
//! 实体之间用 `Weak<Entity>` 借用(所有权在 `Chapter` 聚合里),
//! 落盘时把借用退化成 `EntityId`。

use std::collections::BTreeMap;
use std::sync::Weak;

use serde::{Deserialize, Serialize};

use super::id::EntityId;
use super::store::{EntityRecord, RelationRecord};

/// 状态值(自由表达,避免锁死字段)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Value {
    /// 文本。
    Text(String),
    /// 数值。
    Number(f64),
    /// 布尔。
    Bool(bool),
    /// 列表(元素可嵌套)。
    List(Vec<Value>),
    /// 空值。
    Null,
}

/// 状态变更(追加 / 移除),按顺序叠加到基线上。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Change {
    /// 追加 / 覆盖某个键。
    Add { Key: String, Value: Value },
    /// 移除某个键。
    Remove { Key: String },
}

/// 状态:基线 + 沿事件链叠加的变更。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Status {
    /// 基线键值(后续 `Change` 在此之上叠加)。
    pub Base: BTreeMap<String, Value>,
}

impl Status {
    /// 新建空状态。
    pub fn New() -> Self {
        Self::default()
    }

    /// 应用一条变更(就地)。
    pub fn Apply(&mut self, change: &Change) {
        match change {
            Change::Add { Key, Value } => {
                self.Base.insert(Key.clone(), Value.clone());
            }
            Change::Remove { Key } => {
                self.Base.remove(Key);
            }
        }
    }

    /// 应用一组变更,返回新状态(不修改自身)。
    pub fn Applied(&self, changes: &[Change]) -> Status {
        let mut status = self.clone();
        for change in changes {
            status.Apply(change);
        }
        status
    }
}

/// 实体类型]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    /// 物品
    Item,
    /// 人物 / 角色
    #[default]
    Role,
    /// 组织 / 势力
    Organization,
}

/// 实体之间的关系(回指用 Weak 借用,避免循环)。
#[derive(Debug, Clone)]
pub struct Relation {
    /// 关系对象(借用到实体;所有权在聚合里)。
    pub To: Weak<Entity>,
    /// 关系类型(如 亲人 / 朋友 / 敌人),用于快速 RAG 检索。
    pub Kind: String,
    /// 关系补充说明 / 详情。
    pub Details: String,
}

impl Relation {
    /// 关系 -> 存储:把借用目标升级为 Id(目标已被释放则丢弃)。
    pub fn ToRecord(&self) -> Option<RelationRecord> {
        let target = self.To.upgrade()?;
        Some(RelationRecord {
            To: target.Id,
            Kind: self.Kind.clone(),
            Details: self.Details.clone(),
        })
    }
}

/// 实体模型(人物 / 物品 / 组织等)。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Entity {
    /// 标识 ID,用于存储
    pub Id: EntityId,
    /// 名字。
    pub Name: String,
    /// 实体类型。
    pub EntityType: EntityType,
    /// 简介(外貌、性格、背景等自由描述),会用于快速 RAG 检索。
    #[serde(default)]
    pub Description: String,
    /// 已知信息 / 详情。
    #[serde(default)]
    pub Knowledge: Vec<String>,
    /// 与其他实体的关系(运行时借用;落盘走存储 DTO)。
    #[serde(skip)]
    pub Relations: Vec<Relation>,
    /// 初始状态基线
    #[serde(default)]
    pub Base: Status,
}

impl Entity {
    /// 新建一个实体。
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

    /// 运行时实体 -> 存储实体(关系 Weak -> 目标 Id)。
    pub fn ToRecord(&self) -> EntityRecord {
        EntityRecord {
            Id: self.Id,
            Name: self.Name.clone(),
            EntityType: self.EntityType,
            Description: self.Description.clone(),
            Knowledge: self.Knowledge.clone(),
            Relations: self.Relations.iter().filter_map(|r| r.ToRecord()).collect(),
            Base: self.Base.clone(),
        }
    }
}
