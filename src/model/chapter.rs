#![allow(non_snake_case)]

//! 表示章节的结构体
//!
//! - 运行时用 `Arc` / `Weak` 直链,不直接序列化;
//! - `ToRecord` / `FromRecord` 负责与"存储 DTO"(`ChapterRecord`,带 Id)互转;
//! - `Save` / `Load` 在此基础上实现工程目录的导入导出。

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Weak};

use serde::de::DeserializeOwned;
use serde::Serialize;

use super::background::{Setting, TimeType, WorldRule};
use super::entity::{Entity, Relation};
use super::event::{Event, NormalEvent, Participant};
use super::graph::{Branch, Chan};
use super::id::{BranchId, EntityId, EventId, PlaceId, ChapterId};
use super::space::{Place, PlaceLink};
use super::store::{
    BranchRecord, EntityRecord, EventRecord, PlaceRecord, ChapterMetaRecord, ChapterRecord,
};

/// 一个章节(回,运行时聚合)。
#[derive(Debug, Clone, Default)]
pub struct Chapter {
    /// 章节 ID。
    pub Id: ChapterId,
    /// 标题。
    pub Title: String,
    /// 背景:时间类型。
    pub TimeTypes: Vec<TimeType>,
    /// 背景:世界规则。
    pub Rules: Vec<WorldRule>,
    /// 背景:通用设定条目。
    pub Settings: Vec<Setting>,
    /// 实体(人物 / 物品 / 组织),所有权在此。
    pub Entities: Vec<Arc<Entity>>,
    /// 地点,所有权在此。
    pub Places: Vec<Arc<Place>>,
    /// 事件,所有权在此(分支通过 `Arc<Event>` 引用)。
    pub Events: Vec<Arc<Event>>,
    /// 分支 / 版本管理。
    pub Chain: Chan,
}

impl Chapter {
    /// 新建一个空故事。
    pub fn New(title: impl Into<String>) -> Self {
        Self {
            Id: ChapterId::New(),
            Title: title.into(),
            TimeTypes: Vec::new(),
            Rules: Vec::new(),
            Settings: Vec::new(),
            Entities: Vec::new(),
            Places: Vec::new(),
            Events: Vec::new(),
            Chain: Chan::default(),
        }
    }

    /// 转成可序列化的存储 DTO(所有链接退化为 Id)。
    pub fn ToRecord(&self) -> ChapterRecord {
        let entities: Vec<EntityRecord> = self.Entities.iter().map(|e| e.ToRecord()).collect();
        let places: Vec<PlaceRecord> = self.Places.iter().map(|p| p.ToRecord()).collect();

        // 事件:直接来自 Chapter.Events(只导出普通事件)。
        let events: Vec<EventRecord> = self
            .Events
            .iter()
            .filter_map(|e| match &**e {
                Event::NormalEvent(ne) => Some(ne.ToRecord()),
                _ => None,
            })
            .collect();

        // 分支:父分支 / 锚点 / 链头都退化成 Id。
        let branches: Vec<BranchRecord> =
            self.Chain.Branches.iter().map(|b| b.ToRecord()).collect();

        ChapterRecord {
            Id: self.Id,
            Title: self.Title.clone(),
            TimeTypes: self.TimeTypes.clone(),
            Rules: self.Rules.clone(),
            Settings: self.Settings.clone(),
            Places: places,
            Entities: entities,
            Events: events,
            Branches: branches,
        }
    }

    /// 工程导出:把故事写成一个目录(多种文件),预留 `rag/` 给后续检索数据。
    ///
    /// 目录结构:
    /// ```text
    /// <dir>/
    /// ├── chapter.json        # 元信息 + 背景(时间类型/规则/设定)
    /// ├── entities/<id>.json  # 每个实体一个文件
    /// ├── places/<id>.json
    /// ├── events/<id>.json
    /// ├── branches/<id>.json
    /// └── rag/                # 预留给 RAG(向量/索引/知识库),由 RAG 模块写入
    /// ```
    pub fn Save(&self, dir: impl AsRef<Path>) -> Result<(), String> {
        let dir = dir.as_ref();
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;

        // 元信息 + 背景
        let meta = ChapterMetaRecord {
            Id: self.Id,
            Title: self.Title.clone(),
            TimeTypes: self.TimeTypes.clone(),
            Rules: self.Rules.clone(),
            Settings: self.Settings.clone(),
        };
        Self::WriteJson(&dir.join("chapter.json"), &meta)?;

        // 实体:一个实体一个文件
        let entities_dir = dir.join("entities");
        std::fs::create_dir_all(&entities_dir).map_err(|e| e.to_string())?;
        for e in &self.Entities {
            let rec = e.ToRecord();
            Self::WriteJson(&entities_dir.join(format!("{}.json", rec.Id)), &rec)?;
        }

        // 地点
        let places_dir = dir.join("places");
        std::fs::create_dir_all(&places_dir).map_err(|e| e.to_string())?;
        for p in &self.Places {
            let rec = p.ToRecord();
            Self::WriteJson(&places_dir.join(format!("{}.json", rec.Id)), &rec)?;
        }

        // 事件
        let events_dir = dir.join("events");
        std::fs::create_dir_all(&events_dir).map_err(|e| e.to_string())?;
        for ev in &self.Events {
            if let Event::NormalEvent(ne) = &**ev {
                let rec = ne.ToRecord();
                Self::WriteJson(&events_dir.join(format!("{}.json", rec.Id)), &rec)?;
            }
        }

        // 分支
        let branches_dir = dir.join("branches");
        std::fs::create_dir_all(&branches_dir).map_err(|e| e.to_string())?;
        for b in &self.Chain.Branches {
            let rec = b.ToRecord();
            Self::WriteJson(&branches_dir.join(format!("{}.json", rec.Id)), &rec)?;
        }

        // RAG 预留目录(向量 / 索引 / 知识库)
        std::fs::create_dir_all(dir.join("rag")).map_err(|e| e.to_string())?;

        Ok(())
    }

    /// 导入:从目录读取并重建运行时故事
    pub fn Load(dir: impl AsRef<Path>) -> Result<Chapter, String> {
        let dir = dir.as_ref();

        let meta_text = std::fs::read_to_string(dir.join("chapter.json"))
            .map_err(|e| format!("读取 chapter.json 失败:{}", e))?;
        let meta: ChapterMetaRecord =
            serde_json::from_str(&meta_text).map_err(|e| format!("解析 chapter.json 失败:{}", e))?;

        let entities: Vec<EntityRecord> = Self::ReadJsonDir(&dir.join("entities"))?;
        let places: Vec<PlaceRecord> = Self::ReadJsonDir(&dir.join("places"))?;
        let events: Vec<EventRecord> = Self::ReadJsonDir(&dir.join("events"))?;
        let branches: Vec<BranchRecord> = Self::ReadJsonDir(&dir.join("branches"))?;

        let record = ChapterRecord {
            Id: meta.Id,
            Title: meta.Title,
            TimeTypes: meta.TimeTypes,
            Rules: meta.Rules,
            Settings: meta.Settings,
            Places: places,
            Entities: entities,
            Events: events,
            Branches: branches,
        };
        Ok(Self::FromRecord(record))
    }

    /// 存储 -> 运行时:重建实体关系、地点连接、事件链与分支。
    pub fn FromRecord(record: ChapterRecord) -> Self {
        // 实体:先建 Arc,再回填关系。
        let mut entities: Vec<Arc<Entity>> = record
            .Entities
            .iter()
            .map(|r| {
                Arc::new(Entity {
                    Id: r.Id,
                    Name: r.Name.clone(),
                    EntityType: r.EntityType,
                    Description: r.Description.clone(),
                    Knowledge: r.Knowledge.clone(),
                    Relations: Vec::new(),
                    Base: r.Base.clone(),
                })
            })
            .collect();
        let ent_index: HashMap<EntityId, usize> = record
            .Entities
            .iter()
            .enumerate()
            .map(|(i, r)| (r.Id, i))
            .collect();
        for i in 0..entities.len() {
            let rels: Vec<Relation> = record.Entities[i]
                .Relations
                .iter()
                .filter_map(|rr| {
                    let &j = ent_index.get(&rr.To)?;
                    Some(Relation {
                        To: Arc::downgrade(&entities[j]),
                        Kind: rr.Kind.clone(),
                        Details: rr.Details.clone(),
                    })
                })
                .collect();
            unique_mut(&mut entities[i]).Relations = rels;
        }

        // 地点:先建 Arc,再回填借用边。
        let mut places: Vec<Arc<Place>> = record
            .Places
            .iter()
            .map(|r| {
                Arc::new(Place {
                    Id: r.Id,
                    Name: r.Name.clone(),
                    Details: r.Details.clone(),
                    Coordinates: r.Coordinates.clone(),
                    Links: Vec::new(),
                })
            })
            .collect();
        let place_index: HashMap<PlaceId, usize> = record
            .Places
            .iter()
            .enumerate()
            .map(|(i, r)| (r.Id, i))
            .collect();
        for i in 0..places.len() {
            let rec = &record.Places[i];
            let links: Vec<PlaceLink> = rec
                .Links
                .iter()
                .filter_map(|lr| {
                    let &ti = place_index.get(&lr.To)?;
                    Some(PlaceLink {
                        To: Arc::downgrade(&places[ti]),
                        Kind: lr.Kind.clone(),
                        Details: lr.Details.clone(),
                    })
                })
                .collect();
            unique_mut(&mut places[i]).Links = links;
        }

        // 事件:先建 Arc(链接留空),再"子先父后"回填。
        //    Next 是强引用,只有先建好子节点,父节点的 Arc 才能保持唯一(get_mut 成功)。
        let mut events: Vec<Arc<Event>> = record
            .Events
            .iter()
            .map(|r| {
                Arc::new(Event::NormalEvent(NormalEvent {
                    Id: r.Id,
                    Title: r.Title.clone(),
                    Summary: r.Summary.clone(),
                    Details: r.Details.clone(),
                    Participants: Vec::new(),
                    Location: None,
                    Time: r.Time.clone(),
                    Source: r.Source,
                    Status: r.Status,
                    Next: Vec::new(),
                    Last: Vec::new(),
                    Position: r.Position,
                    Branch: None,
                }))
            })
            .collect();
        let ev_index: HashMap<EventId, usize> = record
            .Events
            .iter()
            .enumerate()
            .map(|(i, r)| (r.Id, i))
            .collect();

        // 分支:先建骨架并回填 Id / Parent / Anchor(Weak)。
        //    Head 要等事件回填完再设置,避免提前产生强引用导致 get_mut 失败。
        let mut branches: Vec<Arc<Branch>> = record
            .Branches
            .iter()
            .map(|r| Arc::new(Branch::New(r.Name.clone())))
            .collect();
        let br_index: HashMap<BranchId, usize> = record
            .Branches
            .iter()
            .enumerate()
            .map(|(i, r)| (r.Id, i))
            .collect();
        for i in 0..branches.len() {
            let rec = &record.Branches[i];
            let parent = rec
                .Parent
                .and_then(|pid| br_index.get(&pid).map(|&j| Arc::downgrade(&branches[j])));
            let anchor = rec
                .Anchor
                .and_then(|eid| ev_index.get(&eid).map(|&j| Arc::downgrade(&events[j])));
            let b = unique_mut(&mut branches[i]);
            b.Id = rec.Id;
            b.Parent = parent;
            b.Anchor = anchor;
        }

        // 事件回填:参与者 / 地点 / 所属分支 / 后继 / 前驱。
        for i in Self::ReverseTopo(&record.Events, &ev_index) {
            let rec = &record.Events[i];
            let participants: Vec<Participant> = rec
                .Participants
                .iter()
                .filter_map(|p| {
                    let &ei = ent_index.get(&p.Entity)?;
                    Some(Participant {
                        Entity: entities[ei].clone(),
                        Changes: p.Changes.clone(),
                    })
                })
                .collect();
            let location = rec
                .Location
                .and_then(|id| place_index.get(&id).map(|&pi| places[pi].clone()));
            let branch = rec
                .Branch
                .and_then(|id| br_index.get(&id).map(|&bi| branches[bi].clone()));
            let next: Vec<Arc<Event>> = rec
                .Next
                .iter()
                .filter_map(|id| ev_index.get(id).map(|&j| events[j].clone()))
                .collect();
            let last: Vec<Weak<Event>> = rec
                .Last
                .iter()
                .filter_map(|id| ev_index.get(id).map(|&j| Arc::downgrade(&events[j])))
                .collect();
            let e = match &mut *unique_mut(&mut events[i]) {
                Event::NormalEvent(e) => e,
                Event::EventChan(_) => continue,
            };
            e.Participants = participants;
            e.Location = location;
            e.Branch = branch;
            e.Next = next;
            e.Last = last;
        }

        // 分支头:事件就绪后再设置。
        for i in 0..branches.len() {
            let head = record.Branches[i]
                .Head
                .and_then(|eid| ev_index.get(&eid).map(|&j| events[j].clone()));
            branches[i].SetHead(head);
        }

        let mut chain = Chan::default();
        chain.Current = branches.first().map(Arc::downgrade);
        chain.Branches = branches;

        Chapter {
            Id: record.Id,
            Title: record.Title,
            TimeTypes: record.TimeTypes,
            Rules: record.Rules,
            Settings: record.Settings,
            Places: places,
            Entities: entities,
            Events: events,
            Chain: chain,
        }
    }

    /// 逆拓扑排序(子节点先于父节点),用于回填 `Next` 强引用。
    fn ReverseTopo(events: &[EventRecord], idx: &HashMap<EventId, usize>) -> Vec<usize> {
        fn dfs(
            i: usize,
            events: &[EventRecord],
            idx: &HashMap<EventId, usize>,
            visited: &mut [bool],
            out: &mut Vec<usize>,
        ) {
            if visited[i] {
                return;
            }
            visited[i] = true;
            for id in &events[i].Next {
                if let Some(&j) = idx.get(id) {
                    dfs(j, events, idx, visited, out);
                }
            }
            out.push(i);
        }

        let mut visited = vec![false; events.len()];
        let mut out = Vec::with_capacity(events.len());
        for i in 0..events.len() {
            dfs(i, events, idx, &mut visited, &mut out);
        }
        out
    }

    /// 写一个 JSON 文件(内部工具)。
    fn WriteJson<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
        let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| format!("写入 {} 失败:{}", path.display(), e))
    }

    /// 读取目录下所有 `.json` 文件为一个集合(目录不存在视为空,内部工具)。
    fn ReadJsonDir<T: DeserializeOwned>(dir: &Path) -> Result<Vec<T>, String> {
        let mut out = Vec::new();
        if !dir.exists() {
            return Ok(out);
        }
        for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let value = serde_json::from_str(&text)
                .map_err(|e| format!("解析 {} 失败:{}", path.display(), e))?;
            out.push(value);
        }
        Ok(out)
    }
}

/// 构建阶段获取唯一可变引用。
///
/// `Arc::get_mut` 在存在 `Weak` 引用时也会返回 `None`,而导入时需要先建 `Arc`、再用 `Weak` 互联。此处强引用唯一且单线程构建,不存在并发升级 `Weak` 的情况,因此可以安全地直接取内部可变引用。
fn unique_mut<T>(arc: &mut Arc<T>) -> &mut T {
    assert_eq!(Arc::strong_count(arc), 1, "构建阶段应只有一个强引用");
    // SAFETY: 断言保证没有其它 Arc;构建期间没有其它线程访问这些节点。
    unsafe { &mut *(Arc::as_ptr(arc) as *mut T) }
}
