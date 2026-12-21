#![allow(non_snake_case)]

use anyhow::Result;

use super::{Command, Flags};

/// 后执行阶段:依赖配置与项目状态稳定后执行。
/// 处理完的命令直接 `exit(0)`;需要继续启动服务的返回即可。
pub fn Run(flags: &Flags) -> Result<()> {
    match &flags.command {
        // 运行:继续启动服务
        Command::Run => {}
        // 前执行已处理
        Command::Help | Command::InitConfig(_) => {}
    }

    Ok(())
}
