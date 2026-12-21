# StoryForge AI 与 MCP 规划

## 1. 目标

- 用 **async-openai**(OpenAI 兼容)作为统一 AI 客户端:DeepSeek / Qwen / 本地 vLLM / Ollama 都走同一协议。
- **多 Agent 协作**:导演(Director)、演员(Actor)、世界(World)、编辑态快速生成(QuickEdit)。
- **MCP** 做插件化:把外部工具/资源(检索、文件、自定义服务)注入 Agent。
- 与现有运行时模型(`Story / Event / Entity / Change / Chan`)和**目录工程存储**对齐。
- **前缀缓存友好**:长上下文、RAG、分支裁剪都要保持高命中。

## 2. AI 层(async-openai)

### 2.1 依赖与特性

```toml
async-openai = { version = "0.43", features = ["chat-completion", "byot"] }
```

- `chat-completion`:chat / streaming / tool calling。
- `byot`:自定义响应类型,拿到 DeepSeek 的 `prompt_cache_hit_tokens` / `prompt_cache_miss_tokens`。

### 2.2 配置(`config.yaml` 新增 `ai` 段)

```yaml
ai:
  base_url: https://api.deepseek.com/v1   # 可换成任意 OpenAI 兼容端点
  api_key_env: DEEPSEEK_API_KEY           # key 只从环境变量读,不落盘
  model: deepseek-chat
  temperature: 0.7
  max_tokens: 2048
  timeout_secs: 60
```

### 2.3 核心数据结构(`runtime/llm.rs`)

```rust
pub enum AgentRole { Director, Actor, World, QuickEdit }

pub struct Agent {
    pub Name: String,
    pub Role: AgentRole,
    pub Model: String,        // 覆盖默认模型
    pub SystemPrompt: String, // 角色设定
    pub Temperature: f32,
    pub Tools: Vec<String>,   // MCP / 内置工具名
}

pub struct ChatMessage { pub Role: String, pub Content: String }

pub struct Usage { // 复用会话统计
    pub PromptTokens: u32,
    pub CompletionTokens: u32,
    pub CacheHitTokens: u32,
    pub CacheMissTokens: u32,
    pub CacheHitRate: f64,
}

pub struct ChatReply {
    pub Content: String,
    pub Usage: Option<Usage>,
    pub ToolCalls: Vec<ToolCall>,
}
```

### 2.4 客户端封装

```rust
pub struct LlmClient {
    client: async_openai::Client<OpenAIConfig>,
    default_model: String,
}

impl LlmClient {
    pub fn New(cfg: &AiConfig) -> anyhow::Result<Self>;
    pub async fn Chat(&self, agent: &Agent, messages: &[ChatMessage]) -> anyhow::Result<ChatReply>;
    pub async fn ChatStream(&self, agent: &Agent, messages: &[ChatMessage]) -> anyhow::Result<ChatStream>;
}
```

- 统一 `OpenAIConfig::with_api_base/with_api_key`。
- `Chat` 用 `create_byot` 拿完整 usage;记录缓存命中率。

### 2.5 Agent 角色与职责

| Agent | 输入 | 输出 | 是否进世界状态 |
|---|---|---|---|
| **Actor** | 角色信息集 + 当前状态 + 环境 | 候选 `Event` + `Changes` | 审核后进 |
| **Director** | 候选事件 + 上下文 | 裁决 / 编排建议 | — |
| **World** | 已通过事件 | 应用 `Changes`、推进状态 | 是 |
| **QuickEdit** | 选中的局部上下文 | 草稿(建议) | 默认不进 |

与模型的对接:
- 生成 `Event { Status: Candidate, Source: Actor/Director/QuickEdit, Participants: [Participant{ Character, Changes }] }`。
- Director 审核 → `Canon` 或 `Rejected`;World 把 `Changes` 应用到 `Entity.Base`。
- QuickEdit 产物默认草稿,用户接受后才走正式写入。

### 2.6 Prompt 组装(前缀缓存友好)

- **稳定前缀**(system + 世界观/RAG 摘要 + 已定稿历史)放最前,保证 token 前缀不变;
- **易变内容**(本轮问题、临时状态)放最后;
- 只追加、不改前缀;分支 = 不同后缀,共享前缀仍命中。

## 3. MCP 层(`runtime/mcp.rs`)

### 3.1 方向

1. **作为 MCP 客户端(host)**:连接外部 MCP server(stdio / HTTP+SSE),把其 `tools` / `resources` 注入 Agent。
2. (可选)**作为 MCP server**:把 StoryForge 能力(`get_event`, `add_event`, `search_rag`, `list_entities`)暴露给外部 AI 客户端。

### 3.2 核心结构

```rust
pub enum McpTransport {
    Stdio { Command: String, Args: Vec<String> },
    Http  { Url: String },
}

pub struct McpServerConfig {
    pub Name: String,
    pub Transport: McpTransport,
    pub Enabled: bool,
}

pub struct McpTool {
    pub Name: String,
    pub Description: String,
    pub InputSchema: serde_json::Value, // JSON Schema
}

pub struct McpClient {
    // 连接、初始化、工具缓存
}

impl McpClient {
    pub async fn Connect(cfg: &McpServerConfig) -> anyhow::Result<Self>;
    pub async fn ListTools(&self) -> anyhow::Result<Vec<McpTool>>;
    pub async fn CallTool(&self, name: &str, args: serde_json::Value) -> anyhow::Result<serde_json::Value>;
    pub async fn ListResources(&self) -> anyhow::Result<Vec<String>>;
    pub async fn ReadResource(&self, uri: &str) -> anyhow::Result<String>;
}
```

### 3.3 与 AI 的桥接

- MCP `tools` → OpenAI function/tool schema;
- Agent 一轮回复若含 `tool_calls`,由 `LlmClient` 调 `McpClient::CallTool`,把结果回填继续对话(tool loop);
- 工具调用可挂**回调钩子**(`on_tool_call`, `on_generate`, `on_commit`)。

### 3.4 配置(`config.yaml` 新增 `mcp` 段)

```yaml
mcp:
  servers:
    - name: filesystem
      transport: stdio
      command: npx
      args: ["-y", "@modelcontextprotocol/server-filesystem", "."]
      enabled: true
```

### 3.5 安全

- 工具白名单、超时、调用审计;
- API key 只从环境变量读,绝不落盘/提交;
- MCP server 来源与权限需可控。

## 4. 模块结构

```
src/runtime/            # 本地开发,暂不提交(.gitignore)
├── mod.rs
├── llm.rs              # async-openai 客户端 + Agent 定义
├── mcp.rs              # MCP 客户端(工具/资源)
├── model.rs            # 世界状态机 / 运行时状态
└── prompt.rs           # Prompt 组装(RAG 上下文 / 角色约束 / 缓存友好)
```

> 说明:`src/runtime` 目前被 `.gitignore` 排除;等 AI/MCP 骨架稳定后再决定是否纳入版本库。
> 注意:当前 `main.rs` 有 `mod runtime;`,因此**新克隆需要 runtime 目录才能编译**——等实现稳定后建议解除忽略并提交。

## 5. 落地路线

1. `LlmClient` + `Agent` 基础:单轮 chat、usage/缓存统计。
2. Actor / Director 双 Agent:候选事件 → 审核。
3. World 状态机:应用 `Changes`、推进 `Entity.Base`。
4. MCP 客户端 + 工具调用循环。
5. RAG 接入:知识写入工程目录 `rag/`,检索结果进 Prompt 稳定前缀。
6. 前缀缓存优化 + 遥测(session 记录每轮命中率)。

## 6. 待确认

1. 默认 provider / `base_url` / `model`?(目前按 DeepSeek)
2. 先接哪个 MCP server 做验证?(filesystem / 自定义)
3. 是否也要把 StoryForge 暴露成 MCP server?
