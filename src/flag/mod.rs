#![allow(non_snake_case)]

//! 命令行参数处理(clap)。
//!
//! 分两个阶段:
//! - 前执行(pre):配置初始化、安装等,不需要完整初始化即可执行;
//! - 后执行(post):依赖配置与项目稳定状态后才能执行。

use clap::{Args, CommandFactory, Parser, Subcommand};

pub mod post;
pub mod pre;

/// 解析后的命令行参数(供消费的结构体)。
#[derive(Debug, Parser)]
#[command(
    name = "StoryForge",
    version,
    about = "AI 协作写作框架",
    arg_required_else_help = true,
    disable_help_subcommand = true
)]
pub struct Flags {
    #[command(subcommand)]
    pub command: Command,
}

impl Flags {
    /// 打印帮助信息。
    pub fn PrintHelp() {
        let _ = Self::command().print_help();
        println!();
    }
}

/// 子命令(必填,一次一个)。
#[derive(Debug, Subcommand)]
pub enum Command {
    /// 显示帮助。
    Help,
    /// 显式运行服务。
    Run,
    /// 写入默认配置到文件并退出。
    InitConfig(InitConfig),
}

/// init-config 子命令的参数。
#[derive(Debug, Args)]
pub struct InitConfig {
    /// 配置文件路径。
    #[arg(long, default_value = "config.yaml")]
    pub path: String,
}