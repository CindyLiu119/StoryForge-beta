#![allow(non_snake_case)]

//! 通用接口:健康检查与全局配置的读取 / 修改 / 保存。
//!
//! 配置由 `core::statu` 以全局单例持有(整个进程只有一份);
//! 这里只负责 HTTP 适配、字段合并与错误响应。

use axum::http::StatusCode;
use axum::{extract::rejection::JsonRejection, Json, response::IntoResponse};
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn};

use crate::core::config::Config;
use crate::core::statu;

/// 健康检查 / 示例接口。
pub async fn Hello() -> &'static str {
    debug!("hello");
    "Hello World"
}

/// 读取当前的全局配置。
pub async fn ShowConfig() -> Json<Config> {
    debug!("config requested");
    Json(statu::Get())
}

/// 修改配置的请求体(仅提供需要改的字段)。
#[derive(Debug, Deserialize)]
pub struct UpdateConfigRequest {
    /// 新的监听地址;`None` 表示保持原值。
    pub host: Option<String>,
    /// 新的监听端口;`None` 表示保持原值。
    pub port: Option<u16>,
}

/// 运行时修改全局配置:直接作用于唯一的 `Config`。
pub async fn UpdateConfig(
    payload: Result<Json<UpdateConfigRequest>, JsonRejection>,
) -> impl IntoResponse {
    // 手动接收 body:把 JSON 解析失败也转成统一的 `{ "error": ... }` 响应。
    let Json(req) = match payload {
        Ok(json) => json,
        Err(rejection) => {
            warn!(error = %rejection.body_text(), "invalid config update request");
            return (
                rejection.status(),
                Json(serde_json::json!({ "error": rejection.body_text() })),
            )
                .into_response();
        }
    };

    // 直接修改这唯一一份全局配置,只覆盖请求里出现的字段。
    statu::Update(|config| {
        if let Some(host) = req.host {
            config.Server.Host = host;
        }
        if let Some(port) = req.port {
            config.Server.Port = port;
        }
    });

    // 返回修改后的完整配置,方便调用方刷新界面。
    let config = statu::Get();
    info!(
        host = %config.Server.Host,
        port = %config.Server.Port,
        "config updated"
    );
    Json(UpdateConfigResponse { config }).into_response()
}

/// 更新配置的响应。
#[derive(Debug, Serialize)]
pub struct UpdateConfigResponse {
    /// 修改后的完整配置。
    pub config: Config,
}

/// 保存配置的响应。
#[derive(Debug, Serialize)]
pub struct SaveConfigResponse {
    /// 是否已成功写入文件。
    pub saved: bool,
    /// 写入文件的那份配置。
    pub config: Config,
}

/// 把当前内存中的配置写回配置文件(覆盖 `config.yaml`)。
pub async fn SaveConfig() -> impl IntoResponse {
    let config = statu::Get();

    // 写入失败时保持内存配置不变,仅返回错误。
    if let Err(err) = config.Save("config.yaml") {
        error!(error = %err, "failed to save config");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": err.to_string() })),
        )
            .into_response();
    }

    info!("config saved to config.yaml");
    Json(SaveConfigResponse {
        saved: true,
        config,
    })
    .into_response()
}

