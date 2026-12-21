#![allow(non_snake_case)]

//! 全局索引 + 细粒度宽松锁。
//!
//! 每个对象都登记为一个 [`Entry`]:`Arc<对象快照>` + 版本号,由一把独立的
//! `RwLock` 保护。因此:
//! - 不同对象互不阻塞(类似 MySQL 的行级锁);
//! - 读路径拿读锁克隆 `Arc` 快照后立即释放,写路径拿写锁修改并让版本 +1;
//! - 重建索引时按 ID 复用旧的 `Entry`,锁与版本不会丢,正在写的句柄仍然互斥。
//!
//! 锁序约定:全局索引锁是外层,`Entry` 锁是内层。**不要**在持有 `Entry` 锁时再调用本模块的全局接口(`Get*` / `Entry*` / `Read*` / `Write*`),否则存在与重建索引交叉的死锁风险。

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, OnceLock, RwLock};

use crate::model::{
    Branch, BranchId, Chapter, ChapterId, Entity, EntityId, Event, EventId, Place, PlaceId, Project,
};

/// 索引中的一个对象:数据快照 + 版本,共用一把读写锁。
pub struct Entry<T> {
    state: RwLock<EntryState<T>>,
}

struct EntryState<T> {
    /// 当前快照。
    Data: Arc<T>,
    /// 版本号:每次写入 +1。
    Version: u64,
}

impl<T> Entry<T> {
    /// 新建一个入口(版本 0)。
    pub fn New(data: Arc<T>) -> Self {
        Self {
            state: RwLock::new(EntryState { Data: data, Version: 0 }),
        }
    }

    /// 读快照:读锁内克隆 `Arc` 与版本,返回后锁已释放。
    pub fn Snapshot(&self) -> (Arc<T>, u64) {
        let guard = self.state.read().expect("entry lock poisoned");
        (guard.Data.clone(), guard.Version)
    }

    /// 在读锁内执行闭包(可同时拿到版本)。
    pub fn Read<R>(&self, f: impl FnOnce(&Arc<T>, u64) -> R) -> R {
        let guard = self.state.read().expect("entry lock poisoned");
        f(&guard.Data, guard.Version)
    }

    /// 在写锁内执行闭包;提交后版本 +1。
    pub fn Write<R>(&self, f: impl FnOnce(&mut Arc<T>, u64) -> R) -> R {
        let mut guard = self.state.write().expect("entry lock poisoned");
        let EntryState { Data, Version } = &mut *guard;
        let out = f(Data, *Version);
        *Version += 1;
        out
    }

    /// 重建索引时换入新数据;引用不同则版本 +1,相同则保持不动。
    pub fn Set(&self, data: Arc<T>) {
        let mut guard = self.state.write().expect("entry lock poisoned");
        if !Arc::ptr_eq(&guard.Data, &data) {
            guard.Data = data;
            guard.Version += 1;
        }
    }

    /// 当前版本号。
    pub fn Version(&self) -> u64 {
        self.state.read().expect("entry lock poisoned").Version
    }
}

/// 各类型的 ID -> [`Entry`] 索引。
#[derive(Default)]
pub struct Index {
    pub Chapters: HashMap<ChapterId, Arc<Entry<Chapter>>>,
    pub Entities: HashMap<EntityId, Arc<Entry<Entity>>>,
    pub Places: HashMap<PlaceId, Arc<Entry<Place>>>,
    pub Events: HashMap<EventId, Arc<Entry<Event>>>,
    pub Branches: HashMap<BranchId, Arc<Entry<Branch>>>,
}

impl Index {
    /// 用一组章节重建索引,复用 `old` 中同 ID 的 `Entry`(保留锁与版本)。
    fn RebuildWith(old: Index, chapters: impl IntoIterator<Item = Arc<Chapter>>) -> Index {
        let mut old = old;
        let mut new = Index::default();

        for chapter in chapters {
            let entry = Reuse(&mut old.Chapters, chapter.Id, chapter.clone());
            entry.Set(chapter.clone());
            new.Chapters.insert(chapter.Id, entry);

            for e in &chapter.Entities {
                let entry = Reuse(&mut old.Entities, e.Id, e.clone());
                entry.Set(e.clone());
                new.Entities.insert(e.Id, entry);
            }

            for p in &chapter.Places {
                let entry = Reuse(&mut old.Places, p.Id, p.clone());
                entry.Set(p.clone());
                new.Places.insert(p.Id, entry);
            }

            for ev in &chapter.Events {
                if let Some(id) = ev.Id() {
                    let entry = Reuse(&mut old.Events, id, ev.clone());
                    entry.Set(ev.clone());
                    new.Events.insert(id, entry);
                }
            }

            for b in &chapter.Chain.Branches {
                let entry = Reuse(&mut old.Branches, b.Id, b.clone());
                entry.Set(b.clone());
                new.Branches.insert(b.Id, entry);
            }
        }

        new
    }
}

/// 从旧表里取回同 ID 的 `Entry`,没有则新建。
fn Reuse<T, Id>(map: &mut HashMap<Id, Arc<Entry<T>>>, id: Id, data: Arc<T>) -> Arc<Entry<T>>
where
    Id: Eq + Hash,
{
    match map.remove(&id) {
        Some(entry) => entry,
        None => Arc::new(Entry::New(data)),
    }
}

static INDEX: OnceLock<RwLock<Index>> = OnceLock::new();

fn Lock() -> &'static RwLock<Index> {
    INDEX.get_or_init(|| RwLock::new(Index::default()))
}

/// 从给定章节重建索引(复用旧锁与版本)。
pub fn Rebuild(chapter: &Chapter) {
    let mut idx = Lock().write().expect("index lock poisoned");
    let old = std::mem::take(&mut *idx);
    *idx = Index::RebuildWith(old, std::iter::once(Arc::new(chapter.clone())));
}

/// 从工程重建索引:收录全部章节(回)及其节点,并与工程共享 `Arc<Chapter>`。
pub fn RebuildProject(project: &Project) {
    let mut idx = Lock().write().expect("index lock poisoned");
    let old = std::mem::take(&mut *idx);
    *idx = Index::RebuildWith(old, project.Chapters.iter().map(|m| m.Chapter.clone()));
}

/// 清空索引(已发出的 `Entry` 句柄仍然有效)。
pub fn Clear() {
    let mut idx = Lock().write().expect("index lock poisoned");
    *idx = Index::default();
}

/// 取章节锁句柄。
pub fn EntryChapter(id: ChapterId) -> Option<Arc<Entry<Chapter>>> {
    Lock()
        .read()
        .expect("index lock poisoned")
        .Chapters
        .get(&id)
        .cloned()
}

/// 取实体锁句柄。
pub fn EntryEntity(id: EntityId) -> Option<Arc<Entry<Entity>>> {
    Lock()
        .read()
        .expect("index lock poisoned")
        .Entities
        .get(&id)
        .cloned()
}

/// 取地点锁句柄。
pub fn EntryPlace(id: PlaceId) -> Option<Arc<Entry<Place>>> {
    Lock()
        .read()
        .expect("index lock poisoned")
        .Places
        .get(&id)
        .cloned()
}

/// 取事件锁句柄。
pub fn EntryEvent(id: EventId) -> Option<Arc<Entry<Event>>> {
    Lock()
        .read()
        .expect("index lock poisoned")
        .Events
        .get(&id)
        .cloned()
}

/// 取分支锁句柄。
pub fn EntryBranch(id: BranchId) -> Option<Arc<Entry<Branch>>> {
    Lock()
        .read()
        .expect("index lock poisoned")
        .Branches
        .get(&id)
        .cloned()
}

/// 按 ID 取章节快照。
pub fn GetChapter(id: ChapterId) -> Option<Arc<Chapter>> {
    EntryChapter(id).map(|e| e.Snapshot().0)
}

/// 按 ID 取实体快照。
pub fn GetEntity(id: EntityId) -> Option<Arc<Entity>> {
    EntryEntity(id).map(|e| e.Snapshot().0)
}

/// 按 ID 取地点快照。
pub fn GetPlace(id: PlaceId) -> Option<Arc<Place>> {
    EntryPlace(id).map(|e| e.Snapshot().0)
}

/// 按 ID 取事件快照。
pub fn GetEvent(id: EventId) -> Option<Arc<Event>> {
    EntryEvent(id).map(|e| e.Snapshot().0)
}

/// 按 ID 取分支快照。
pub fn GetBranch(id: BranchId) -> Option<Arc<Branch>> {
    EntryBranch(id).map(|e| e.Snapshot().0)
}

/// 章节读锁内执行。
pub fn ReadChapter<R>(id: ChapterId, f: impl FnOnce(&Arc<Chapter>, u64) -> R) -> Option<R> {
    EntryChapter(id).map(|e| e.Read(f))
}

/// 章节写锁内执行(版本 +1)。
pub fn WriteChapter<R>(id: ChapterId, f: impl FnOnce(&mut Arc<Chapter>, u64) -> R) -> Option<R> {
    EntryChapter(id).map(|e| e.Write(f))
}

/// 实体读锁内执行。
pub fn ReadEntity<R>(id: EntityId, f: impl FnOnce(&Arc<Entity>, u64) -> R) -> Option<R> {
    EntryEntity(id).map(|e| e.Read(f))
}

/// 实体写锁内执行(版本 +1)。
pub fn WriteEntity<R>(id: EntityId, f: impl FnOnce(&mut Arc<Entity>, u64) -> R) -> Option<R> {
    EntryEntity(id).map(|e| e.Write(f))
}

/// 地点读锁内执行。
pub fn ReadPlace<R>(id: PlaceId, f: impl FnOnce(&Arc<Place>, u64) -> R) -> Option<R> {
    EntryPlace(id).map(|e| e.Read(f))
}

/// 地点写锁内执行(版本 +1)。
pub fn WritePlace<R>(id: PlaceId, f: impl FnOnce(&mut Arc<Place>, u64) -> R) -> Option<R> {
    EntryPlace(id).map(|e| e.Write(f))
}

/// 事件读锁内执行。
pub fn ReadEvent<R>(id: EventId, f: impl FnOnce(&Arc<Event>, u64) -> R) -> Option<R> {
    EntryEvent(id).map(|e| e.Read(f))
}

/// 事件写锁内执行(版本 +1)。
pub fn WriteEvent<R>(id: EventId, f: impl FnOnce(&mut Arc<Event>, u64) -> R) -> Option<R> {
    EntryEvent(id).map(|e| e.Write(f))
}

/// 分支读锁内执行。
pub fn ReadBranch<R>(id: BranchId, f: impl FnOnce(&Arc<Branch>, u64) -> R) -> Option<R> {
    EntryBranch(id).map(|e| e.Read(f))
}

/// 分支写锁内执行(版本 +1)。
pub fn WriteBranch<R>(id: BranchId, f: impl FnOnce(&mut Arc<Branch>, u64) -> R) -> Option<R> {
    EntryBranch(id).map(|e| e.Write(f))
}
