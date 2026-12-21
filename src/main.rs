mod api;
mod core;
mod flag;
mod model;
mod runtime;

#[cfg(test)]
mod unit_testing;

use std::sync::Arc;

use clap::Parser;
use core::config::Config;
use core::{logger, statu};
use model::{Chapter, Project};
use runtime::runtime::{AppState, SharedState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 解析命令行(无参数时 clap 会自动打印帮助)
    let flags = flag::Flags::parse();

    // 前执行,显示帮助、init-config 等不需要完整初始化的命令
    flag::pre::Run(&flags)?;

    // 初始化包级全局配置
    let config = Config::Load("config.yaml")?;
    let log_config = config.Log.clone();
    statu::Init(config);

    // 初始化当前工程:工程直接持有各章节
    let mut project = Project::New("未命名工程");
    project.AddChapter(Arc::new(Chapter::New("未命名章节")));
    let state: SharedState = Arc::new(AppState::New(project));
    state.SyncIndex();

    // 初始化日志(读取配置中的 log 段);logger 需保持存活到进程结束
    let logger = logger::Logger::New(log_config);
    let log_cfg = logger.Config();
    tracing::info!(dir = %log_cfg.Dir.display(), level = %log_cfg.MinLevel, "logger ready");

    // 后执行,配置/日志就绪后处理依赖状态的命令
    flag::post::Run(&flags)?;

    let addr = statu::Get().Addr();

    // 组装路由
    let app = api::router::build(state);

    // 启动服务
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("listening on http://{addr}");
    axum::serve(listener, app).await?;

    Ok(())
}
