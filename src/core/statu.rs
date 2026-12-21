#![allow(non_snake_case)]

use std::sync::{OnceLock, RwLock};

use crate::core::config::Config;

// 全局配置:整个进程共享一份,读写都直接作用于它。
static CONFIG: OnceLock<RwLock<Config>> = OnceLock::new();

/// 初始化全局配置(仅第一次调用生效)。
pub fn Init(config: Config) {
    CONFIG.get_or_init(|| RwLock::new(config));
}

/// 读取配置快照(克隆一份返回)。
pub fn Get() -> Config {
    CONFIG
        .get()
        .expect("global config not initialized: call statu::Init first")
        .read()
        .expect("config lock poisoned")
        .clone()
}

/// 运行时修改配置(写锁,修改后立即对所有读者生效)。
pub fn Update(f: impl FnOnce(&mut Config)) {
    let lock = CONFIG
        .get()
        .expect("global config not initialized: call statu::Init first");
    let mut guard = lock.write().expect("config lock poisoned");
    f(&mut guard);
}

