#![allow(non_snake_case)]

//! 工程聚合根:多个章节(回)的集合。
//!
//! - `Chapters` 按顺序存放各章节(回),`Sort` 与顺序保持一致;
//! - 章节以 `Arc<Chapter>` 共享所有权,便于与 `runtime::index` 共用同一份数据;
//! - `ToRecord` / `FromRecord` 负责与存储 DTO(`ProjectRecord`,带 Id)互转;
//! - `Save` / `Load` 在 `Chapter::Save` / `Chapter::Load` 之上组织工程目录。
//!
//! 目录结构:
//! ```text
//! <dir>/
//! ├── project.json        # 元信息 + 章节顺序
//! └── chapters/<id>/      # 每个章节一个子目录(结构见 `Chapter::Save`)
//! ```

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use super::chapter::Chapter;
use super::id::{ChapterId, ProjectId};
use super::store::{ChapterRef, ProjectRecord};

/// 工程中的一个章节(回)及其排序值。
#[derive(Debug, Clone)]
pub struct ChapterMeta {
    /// 排序值(与 `Project.Chapters` 中的位置一致)。
    pub Sort: u32,
    /// 章节本体,共享所有权。
    pub Chapter: Arc<Chapter>,
}

/// 一个工程(运行时聚合):多个章节(回)。
#[derive(Debug, Clone, Default)]
pub struct Project {
    /// 工程 ID。
    pub Id: ProjectId,
    /// 标题。
    pub Title: String,
    /// 简介。
    pub Description: String,
    /// 章节集合,顺序即阅读顺序。
    pub Chapters: Vec<ChapterMeta>,
    /// 创建时间(Unix 时间戳,秒)。
    pub CreatTime: u64,
    /// 上次更新时间(Unix 时间戳,秒)。
    pub UpdateTime: u64,
}

impl Project {
    /// 新建一个空工程。
    pub fn New(title: impl Into<String>) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Self {
            Id: ProjectId::New(),
            Title: title.into(),
            Description: String::new(),
            Chapters: Vec::new(),
            CreatTime: now,
            UpdateTime: now,
        }
    }

    /// 追加一个章节(回),返回其索引。
    pub fn AddChapter(&mut self, chapter: Arc<Chapter>) -> usize {
        let sort = self.Chapters.len() as u32;
        self.Chapters.push(ChapterMeta { Sort: sort, Chapter: chapter });
        self.Chapters.len() - 1
    }

    /// 在某位置插入一个章节(回),返回其索引。
    pub fn InsertChapter(&mut self, index: usize, chapter: Arc<Chapter>) -> usize {
        let index = index.min(self.Chapters.len());
        self.Chapters.insert(
            index,
            ChapterMeta {
                Sort: index as u32,
                Chapter: chapter,
            },
        );
        self.ResyncSort();
        index
    }

    /// 按 ID 取章节(顺序访问请直接用 `Chapters`,ID 索引见 `runtime::index`)。
    pub fn Find(&self, id: ChapterId) -> Option<&ChapterMeta> {
        self.Chapters.iter().find(|m| m.Chapter.Id == id)
    }

    /// 按 ID 取可变章节;需要修改内容时配合 `Arc::make_mut`。
    pub fn FindMut(&mut self, id: ChapterId) -> Option<&mut Arc<Chapter>> {
        self.Chapters
            .iter_mut()
            .find(|m| m.Chapter.Id == id)
            .map(|m| &mut m.Chapter)
    }

    /// 按标题取章节。
    pub fn FindTitle(&self, title: &str) -> Option<&ChapterMeta> {
        self.Chapters.iter().find(|m| m.Chapter.Title == title)
    }

    /// 移除并返回某位置的章节(回)。
    pub fn RemoveChapter(&mut self, index: usize) -> Option<ChapterMeta> {
        if index >= self.Chapters.len() {
            return None;
        }
        let removed = self.Chapters.remove(index);
        self.ResyncSort();
        Some(removed)
    }

    /// 移动章节顺序(把 `from` 位置的章节移到 `to`)。
    pub fn MoveChapter(&mut self, from: usize, to: usize) -> bool {
        if from >= self.Chapters.len() || to >= self.Chapters.len() {
            return false;
        }
        let meta = self.Chapters.remove(from);
        self.Chapters.insert(to, meta);
        self.ResyncSort();
        true
    }

    /// 章节数量。
    pub fn Len(&self) -> usize {
        self.Chapters.len()
    }

    /// 是否没有章节。
    pub fn IsEmpty(&self) -> bool {
        self.Chapters.is_empty()
    }

    /// 转成可序列化的存储 DTO(只保留元信息与章节引用)。
    pub fn ToRecord(&self) -> ProjectRecord {
        ProjectRecord {
            Id: self.Id,
            Title: self.Title.clone(),
            Description: self.Description.clone(),
            CreatTime: self.CreatTime,
            UpdateTime: self.UpdateTime,
            Chapters: self
                .Chapters
                .iter()
                .enumerate()
                .map(|(i, m)| ChapterRef {
                    Id: m.Chapter.Id,
                    Title: m.Chapter.Title.clone(),
                    Order: i as u32,
                })
                .collect(),
        }
    }

    /// 存储 -> 运行时:按 `ChapterRef.Order` 重排章节。
    pub fn FromRecord(record: ProjectRecord, chapters: Vec<Arc<Chapter>>) -> Self {
        let mut by_id: HashMap<ChapterId, Arc<Chapter>> =
            chapters.into_iter().map(|c| (c.Id, c)).collect();

        let mut refs = record.Chapters;
        refs.sort_by_key(|r| r.Order);

        let mut list: Vec<ChapterMeta> = Vec::with_capacity(refs.len());
        for r in refs {
            if let Some(chapter) = by_id.remove(&r.Id) {
                let sort = list.len() as u32;
                list.push(ChapterMeta {
                    Sort: sort,
                    Chapter: chapter,
                });
            }
        }
        // 记录里未引用到的章节追加到末尾,避免数据丢失。
        for chapter in by_id.into_values() {
            let sort = list.len() as u32;
            list.push(ChapterMeta {
                Sort: sort,
                Chapter: chapter,
            });
        }

        Self {
            Id: record.Id,
            Title: record.Title,
            Description: record.Description,
            CreatTime: record.CreatTime,
            UpdateTime: record.UpdateTime,
            Chapters: list,
        }
    }

    /// 工程导出:元信息 + 每个章节一个子目录。
    pub fn Save(&self, dir: impl AsRef<Path>) -> Result<(), String> {
        let dir = dir.as_ref();
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;

        // 元信息 + 章节顺序
        Self::WriteJson(&dir.join("project.json"), &self.ToRecord())?;

        // 每个章节写到 chapters/<id>/
        let chapters_dir = dir.join("chapters");
        std::fs::create_dir_all(&chapters_dir).map_err(|e| e.to_string())?;
        for meta in &self.Chapters {
            meta.Chapter
                .Save(chapters_dir.join(meta.Chapter.Id.to_string()))?;
        }

        Ok(())
    }

    /// 导入:读取 `project.json` 并按顺序加载所有章节。
    pub fn Load(dir: impl AsRef<Path>) -> Result<Project, String> {
        let dir = dir.as_ref();

        let meta_text = std::fs::read_to_string(dir.join("project.json"))
            .map_err(|e| format!("读取 project.json 失败:{}", e))?;
        let record: ProjectRecord =
            serde_json::from_str(&meta_text).map_err(|e| format!("解析 project.json 失败:{}", e))?;

        let mut refs = record.Chapters.clone();
        refs.sort_by_key(|r| r.Order);

        let chapters_dir = dir.join("chapters");
        let mut chapters = Vec::with_capacity(refs.len());
        for r in refs {
            let sub = chapters_dir.join(r.Id.to_string());
            chapters.push(Arc::new(Chapter::Load(sub)?));
        }

        Ok(Self::FromRecord(record, chapters))
    }

    /// 让 `Sort` 与 `Chapters` 的位置保持一致。
    fn ResyncSort(&mut self) {
        for (i, meta) in self.Chapters.iter_mut().enumerate() {
            meta.Sort = i as u32;
        }
    }

    /// 写一个 JSON 文件(内部工具)。
    fn WriteJson<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
        let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| format!("写入 {} 失败:{}", path.display(), e))
    }
}
