#![allow(non_snake_case)]

use anyhow::Result;

use crate::core::config::Config;

use super::{Command, Flags};

/// 前执行阶段:处理不需要完整初始化的命令。
/// 处理完的命令直接 `exit(0)`;其余返回,继续后续流程。
pub fn Run(flags: &Flags) -> Result<()> {
    match &flags.command {
        // 显示帮助
        Command::Help => {
            Flags::PrintHelp();
            std::process::exit(0);
        }
        // 初始化配置
        Command::InitConfig(cmd) => {
            Config::WriteDefault(&cmd.path)?;
            println!("已写入默认配置:{}(会覆盖原文件)", cmd.path);
            std::process::exit(0);
        }
        // 运行 / 示例等其余指令留待后续阶段处理
        (_)=> {}
    }
    Ok(())
}
