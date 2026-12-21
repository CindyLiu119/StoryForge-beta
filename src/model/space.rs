#![allow(non_snake_case)]

//! 空间模型(地点)。
//!
//! 设计约定:
//! - 运行时用 `Arc<Place>` / `Weak<Place>` 直链,不直接序列化;
//! - 落盘由 `Place::ToRecord` 退化为 `PlaceId`(见 `store::PlaceRecord`);
//! - 连接是"字段 → 带注释的边 → 连接对象":
//!   `Place.Links`(字段)→ `PlaceLink`(边,带 Kind/Details 注释)→ `To: Weak<Place>`(目标对象)。

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use super::id::PlaceId;
use super::store::{PlaceLinkRecord, PlaceRecord};

/// 一条带注释的连接边。
///
/// 起点隐含在所属 `Place` 的 `Links` 字段里,所以这里只需要目标;
/// `Kind` / `Details` 用来描述这条边的性质(通道 / 相邻 / 传送 …)。
#[derive(Debug, Clone)]
pub struct PlaceLink {
    /// 连接到的目标地点(借用,所有权在故事聚合里)。
    pub To: Weak<Place>,
    /// 边的类型 / 注释,如"通道"、"相邻"。
    pub Kind: String,
    /// 边的补充说明。
    pub Details: String,
}

impl PlaceLink {
    /// 取目标地点(已升级)。
    pub fn Target(&self) -> Option<Arc<Place>> {
        self.To.upgrade()
    }

    /// 连接边 -> 存储:目标升级成 Id(目标已释放则丢弃)。
    pub fn ToRecord(&self) -> Option<PlaceLinkRecord> {
        let target = self.Target()?;
        Some(PlaceLinkRecord {
            To: target.Id,
            Kind: self.Kind.clone(),
            Details: self.Details.clone(),
        })
    }
}

/// 地点(运行时模型)。
#[derive(Debug, Clone)]
pub struct Place {
    /// 地点 ID(存储 / 回写用;链接不靠它)。
    pub Id: PlaceId,
    /// 名字。
    pub Name: String,
    /// 详情(自由描述,可用于 RAG 检索)。
    pub Details: String,
    /// 坐标:按维度命名,如 `x/y/z` 或 `经/纬/海拔`,以此支持非平面时空。
    pub Coordinates: HashMap<String, String>,
    /// 带注释的连接边(起点即本地点)。
    pub Links: Vec<PlaceLink>,
}

impl Place {
    /// 新建一个地点。
    pub fn New(name: impl Into<String>) -> Self {
        Self {
            Id: PlaceId::New(),
            Name: name.into(),
            Details: String::new(),
            Coordinates: HashMap::new(),
            Links: Vec::new(),
        }
    }

    /// 添加一条指向 `target` 的连接边。
    pub fn LinkTo(
        &mut self,
        target: &Arc<Place>,
        kind: impl Into<String>,
        details: impl Into<String>,
    ) {
        self.Links.push(PlaceLink {
            To: Arc::downgrade(target),
            Kind: kind.into(),
            Details: details.into(),
        });
    }

    /// 设置一个维度坐标(链式)。
    pub fn WithCoordinate(mut self, axis: impl Into<String>, value: impl Into<String>) -> Self {
        self.Coordinates.insert(axis.into(), value.into());
        self
    }

    /// 运行时地点 -> 存储地点(连接 Weak -> 目标 Id)。
    pub fn ToRecord(&self) -> PlaceRecord {
        PlaceRecord {
            Id: self.Id,
            Name: self.Name.clone(),
            Details: self.Details.clone(),
            Coordinates: self.Coordinates.clone(),
            Links: self.Links.iter().filter_map(|link| link.ToRecord()).collect(),
        }
    }
}
