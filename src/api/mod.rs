//! HTTP 接口层。
//!
//! - [`chapter`] 当前章节(回)及实体的 CRUD、导入导出;
//! - [`handler`] 健康检查与全局配置的读取 / 修改 / 保存;
//! - [`router`] 组装路由,并注入运行时状态 [`crate::runtime::runtime::SharedState`]。

pub mod base;
pub mod router;
