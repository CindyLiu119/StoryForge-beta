//! 运行时模块:Agent(LLM 封装)、世界状态机与运行时索引。

pub mod index;//运行时变量的索引
pub mod llm;//运行时的大语言模型
pub mod model;//世界模型
pub mod runtime;//运行时,将存放状态机,运行时变量,异步控制框架
pub mod function;//此处是真正的CRUD和控制,api和运行时的MCP都调用此处
pub mod tool;//对于function的MCP封装