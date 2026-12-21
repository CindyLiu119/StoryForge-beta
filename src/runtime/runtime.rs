#![allow(non_snake_case)]

//! 状态以 [`SharedState`](Arc<AppState>) 的形式交给 API / MCP 等调用方,

use std::sync::{Arc, RwLock};

use tokio::sync::Notify;

use crate::model::{Chapter, ChapterId, Project};

/// 全局暂停控制,使用宽松读写锁,
pub struct Pause {
    Paused: RwLock<bool>,
    /// 只用于 `Wait` 的定向唤醒;不承担状态分发。
    Notify: Notify,
}

/// 因暂停而被拒绝的操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paused;

impl std::fmt::Display for Paused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "runtime paused")
    }
}

impl std::error::Error for Paused {}

impl Pause {
    /// 新建暂停控制器(默认未暂停)。
    pub fn New() -> Self {
        Self {
            Paused: RwLock::new(false),
            Notify: Notify::new(),
        }
    }

    /// **工具调用入口调用**:暂停中立即返回错误,不等待 Agent 当前操作。
    /// [`Paused`] 后可以直接把错误回传给上层,从而让暂停尽快生效。
    pub fn Check(&self) -> Result<(), Paused> {
        if *self.Paused.read().expect("pause lock poisoned") {
            Err(Paused)
        } else {
            Ok(())
        }
    }

    /// 当前是否处于暂停。
    pub fn IsPaused(&self) -> bool {
        *self.Paused.read().expect("pause lock poisoned")
    }

    /// 暂停全部任务(立即置位,不等待任何 Agent 结束)。
    pub fn PauseAll(&self) {
        *self.Paused.write().expect("pause lock poisoned") = true;
        self.Notify.notify_waiters();
    }

    /// 恢复运行。
    pub fn ResumeAll(&self) {
        *self.Paused.write().expect("pause lock poisoned") = false;
        self.Notify.notify_waiters();
    }

    /// 选择阻塞的调用方使用:暂停时挂起,恢复后返回。
    ///
    /// 与 [`Pause::Check`] 的区别:这里会等恢复;工具入口优先用 `Check`,
    /// 只有确实需要“等一会儿再继续”的场景才用 `Wait`。
    pub async fn Wait(&self) {
        loop {
            // 先注册唤醒,再检查状态,避免检查与挂起之间漏掉一次恢复。
            let notified = self.Notify.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if !self.IsPaused() {
                return;
            }
            notified.await;
        }
    }
}

impl Default for Pause {
    fn default() -> Self {
        Self::New()
    }
}

/// 运行时共享状态:当前工程 + 当前章节指针。
pub struct AppState {
    /// 当前工程(直接持有各章节)。
    Project: RwLock<Project>,
    /// 当前聚焦的章节;`None` 表示工程里没有章节。
    Current: RwLock<Option<ChapterId>>,
    /// 暂停控制(前台用户暂停全部 / 某个 agent)。
    pub Pause: Pause,
}

/// 运行时状态句柄。
pub type SharedState = Arc<AppState>;

impl AppState {
    /// 用给定工程创建状态,默认聚焦第一个章节。
    pub fn New(project: Project) -> Self {
        let current = project.Chapters.first().map(|m| m.Chapter.Id);
        Self {
            Project: RwLock::new(project),
            Current: RwLock::new(current),
            Pause: Pause::New(),
        }
    }

    /// 当前章节 ID。
    pub fn CurrentId(&self) -> Option<ChapterId> {
        *self.Current.read().expect("current lock poisoned")
    }

    /// 切换当前章节;章节不存在时返回 false。
    pub fn SetCurrent(&self, id: ChapterId) -> bool {
        let exists = self
            .Project
            .read()
            .expect("project lock poisoned")
            .Find(id)
            .is_some();
        if exists {
            *self.Current.write().expect("current lock poisoned") = Some(id);
        }
        exists
    }

    /// 当前章节快照(不持锁返回)。
    pub fn Chapter(&self) -> Option<Arc<Chapter>> {
        let id = self.CurrentId()?;
        self.Project
            .read()
            .expect("project lock poisoned")
            .Find(id)
            .map(|m| m.Chapter.clone())
    }

    /// 工程内全部章节快照,顺序即章节顺序。
    pub fn Chapters(&self) -> Vec<Arc<Chapter>> {
        self.Project
            .read()
            .expect("project lock poisoned")
            .Chapters
            .iter()
            .map(|m| m.Chapter.clone())
            .collect()
    }

    /// 修改当前章节。
    pub fn UpdateChapter<R>(&self, f: impl FnOnce(&mut Chapter) -> R) -> Option<R> {
        let id = self.CurrentId()?;
        let mut project = self.Project.write().expect("project lock poisoned");
        let slot = project.FindMut(id)?;
        Some(f(Arc::make_mut(slot)))
    }

    /// 整体修改工程。
    pub fn UpdateProject<R>(&self, f: impl FnOnce(&mut Project) -> R) -> R {
        let mut project = self.Project.write().expect("project lock poisoned");
        f(&mut project)
    }

    /// 工程快照(克隆一份,`Arc<Chapter>` 共享底层数据)。
    pub fn ProjectSnapshot(&self) -> Project {
        self.Project.read().expect("project lock poisoned").clone()
    }

    /// 用当前工程重建运行时索引。
    pub fn SyncIndex(&self) {
        let project = self.Project.read().expect("project lock poisoned");
        crate::runtime::index::RebuildProject(&project);
    }
}
