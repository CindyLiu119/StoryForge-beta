//! 路由组装。
//!
//! 本模块只负责「路径 → handler」的映射;运行时状态 `SharedState` 在最后统一
//! 通过 `with_state` 注入,需要状态的 handler 用 `State<SharedState>` 取出。

use axum::routing::{get, post};
use axum::Router;

use super::{base};
use crate::runtime::runtime::SharedState;
//TODO:之后接入项目的CRUD


/// 组装所有路由,并把运行时状态注入到需要的 handler。
///
/// - `/config*` 使用全局配置,不依赖运行时状态;
/// - `/chapter*` 从「当前工程」的章节集合读写章节与实体。
pub fn build(state: SharedState) -> Router {
    Router::new()
        // 基础与配置
        .route("/", get(base::Hello))
        .route(
            "/config",
            get(base::ShowConfig).post(base::UpdateConfig),
        )
        .route("/config/save", post(base::SaveConfig))
        // 统一注入状态;不取 `State` 的 handler 同样可以挂在这个 Router 上。
        .with_state(state)
}
