#![allow(non_snake_case)]

//! 叙事链:类似 Git 的剧情分支 / 版本管理。
//!
//! - `Commit`:一次版本(指向某个链头事件,带父提交)。
//! - `Branch`:一条剧情线(分支头、分支上的提交、父分支、分叉锚点)。
//! - `Chan`  :仓库,拥有所有分支;当前分支 / HEAD 用 `Weak` 借用。
//!
//! 关系约定:分支头 / 提交用 `Arc`(共享,不复制);父分支、父提交、
//! 分叉锚点用 `Weak`(借用,避免循环)。可变字段(分支头、提交列表)用 `RwLock`。

use std::sync::{Arc, RwLock, Weak};

use super::event::Event;
use super::id::BranchId;
use super::store::BranchRecord;

/// 一次提交 / 版本(类似 Git commit)。
#[derive(Debug, Clone)]
pub struct Commit {
    /// 该版本指向的链头事件。
    pub Head: Arc<Event>,
    /// 父提交(借用;首个提交为 None)。
    pub Parent: Option<Weak<Commit>>,
    /// 提交说明。
    pub Message: String,
}

impl Commit {
    /// 取父提交(已升级)。
    pub fn ParentCommit(&self) -> Option<Arc<Commit>> {
        self.Parent.as_ref().and_then(|w| w.upgrade())
    }
}

/// 一条剧情分支。
#[derive(Debug)]
pub struct Branch {
    /// 分支标识(存储 / 回写用;链接不用它)。
    pub(crate) Id: BranchId,
    /// 分支名(如 main / 支线-女主)。
    pub(crate) Name: String,
    /// 当前链头事件。
    pub(crate) Head: RwLock<Option<Arc<Event>>>,
    /// 从哪个事件分叉(借用)。
    pub(crate) Anchor: Option<Weak<Event>>,
    /// 父分支(借用;主干为 None)。
    pub(crate) Parent: Option<Weak<Branch>>,
    /// 分支上的提交记录。
    pub(crate) Commits: RwLock<Vec<Arc<Commit>>>,
}

impl Branch {
    /// 新建一条空分支。
    pub fn New(name: impl Into<String>) -> Self {
        Self {
            Id: BranchId::New(),
            Name: name.into(),
            Head: RwLock::new(None),
            Anchor: None,
            Parent: None,
            Commits: RwLock::new(Vec::new()),
        }
    }

    /// 当前链头事件。
    pub fn Head(&self) -> Option<Arc<Event>> {
        self.Head.read().expect("branch head lock").clone()
    }

    /// 设置链头事件。
    pub fn SetHead(&self, event: Option<Arc<Event>>) {
        *self.Head.write().expect("branch head lock") = event;
    }

    /// 分叉锚点(已升级)。
    pub fn Anchor(&self) -> Option<Arc<Event>> {
        self.Anchor.as_ref().and_then(|w| w.upgrade())
    }

    /// 父分支(已升级)。
    pub fn ParentBranch(&self) -> Option<Arc<Branch>> {
        self.Parent.as_ref().and_then(|w| w.upgrade())
    }

    /// 分支上的提交记录(快照)。
    pub fn Commits(&self) -> Vec<Arc<Commit>> {
        self.Commits.read().expect("branch commits lock").clone()
    }

    /// 追加一条提交。
    fn PushCommit(&self, commit: Arc<Commit>) {
        self.Commits
            .write()
            .expect("branch commits lock")
            .push(commit);
    }

    /// 分支 -> 存储(父分支 / 锚点 / 链头都退化为 Id)。
    pub fn ToRecord(&self) -> BranchRecord {
        BranchRecord {
            Id: self.Id,
            Name: self.Name.clone(),
            Parent: self.ParentBranch().map(|p| p.Id),
            Anchor: self.Anchor().and_then(|a| a.Id()),
            Head: self.Head().and_then(|h| h.Id()),
        }
    }
}

/// 叙事链 / 版本仓库(类似 Git 仓库)。
#[derive(Debug, Clone, Default)]
pub struct Chan {
    /// 所有分支(所有权在此)。
    pub Branches: Vec<Arc<Branch>>,
    /// 当前分支(借用)。
    pub Current: Option<Weak<Branch>>,
    /// 当前 HEAD 指向的提交(借用)。
    pub Head: Option<Weak<Commit>>,
}

impl Chan {
    /// 新建空仓库。
    pub fn New() -> Self {
        Self::default()
    }

    /// 新建并登记一个分支;若是第一个分支则设为当前。
    pub fn AddBranch(&mut self, name: impl Into<String>) -> Arc<Branch> {
        let branch = Arc::new(Branch::New(name));
        self.Branches.push(branch.clone());
        if self.Current.is_none() {
            self.Current = Some(Arc::downgrade(&branch));
        }
        branch
    }

    /// 从父分支的某个锚点事件分叉出新分支(派生)。
    pub fn Fork(
        &mut self,
        parent: &Arc<Branch>,
        name: impl Into<String>,
        anchor: Arc<Event>,
    ) -> Arc<Branch> {
        let branch = Arc::new(Branch {
            Id: BranchId::New(),
            Name: name.into(),
            Head: RwLock::new(Some(anchor.clone())),
            Anchor: Some(Arc::downgrade(&anchor)),
            Parent: Some(Arc::downgrade(parent)),
            Commits: RwLock::new(Vec::new()),
        });
        self.Branches.push(branch.clone());
        branch
    }

    /// 切换当前分支。
    pub fn Switch(&mut self, branch: &Arc<Branch>) {
        self.Current = Some(Arc::downgrade(branch));
    }

    /// 取当前分支(已升级)。
    pub fn CurrentBranch(&self) -> Option<Arc<Branch>> {
        self.Current.as_ref().and_then(|w| w.upgrade())
    }

    /// 取当前分支的链头事件。
    pub fn CurrentHead(&self) -> Option<Arc<Event>> {
        self.CurrentBranch().and_then(|b| b.Head())
    }

    /// 在分支上提交一个版本:链头推进到 `event`,记录父提交。
    pub fn Commit(
        &mut self,
        branch: &Arc<Branch>,
        event: Arc<Event>,
        message: impl Into<String>,
    ) -> Arc<Commit> {
        let commit = Arc::new(Commit {
            Head: event.clone(),
            Parent: self.Head.clone(),
            Message: message.into(),
        });
        branch.PushCommit(commit.clone());
        branch.SetHead(Some(event));
        self.Head = Some(Arc::downgrade(&commit));
        commit
    }

    /// 回退分支链头到某个事件(丢弃其后缀;提交历史保留,便于追溯)。
    pub fn Rollback(&mut self, branch: &Arc<Branch>, anchor: Arc<Event>) {
        branch.SetHead(Some(anchor));
    }
}
