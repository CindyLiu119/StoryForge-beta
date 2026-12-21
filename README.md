<p align="center">
  <img src="docs/logo.svg" alt="StoryForge" width="560">
</p>

> 以辅助创作、激发灵感为目标,减去小说创作中的繁琐部分,解决现有 AI 小说创作辅助的几个问题,并增加新的能力。

StoryForge 是一个面向长篇小说 / 同人创作的 **AI 协作写作框架**。它要解决的不只是"让 AI 写一段话",而是"让 AI 和作者一起,稳定地、有风格地、有结构地写完一整部作品"。

---

## 我们的目标

### 1. 长篇创作不"失忆"

让 AI 在长期、长篇的创作中保持**人设稳定、设定一致、记忆清晰**,不随上下文变长而出现人设漂移、设定冲突和记忆错乱。

### 2. 去掉"AI 味"

让作品摆脱同质化、情感空洞、情节可预测、人物模板化、对话单一、场景雷同、句式僵化等 AI 创作的通病,写出有"活人味"、有作者独特生命体验的文字。

这里的"风格"不只是换词润色,而是在**保留设定、事件因果、人物意图、情绪走向等语义不变**的前提下,让文字真正变成作者想表达的那一种表达方式。

### 3. 剧情多样、可编排、有灵感

让故事充满可预测性之外的张力与随机性;同时让作者能真正**把握方向和随时调整**,像编排一样驾驭整个故事,而不是被 AI 牵着走。**减少 AI 的套路和八股味**。

### 4. 尽可能降低 AI 创作的成本

在保证质量的前提下,尽可能压低创作的经济与时间成本。

### 5. 高扩展性

让框架本身可以灵活扩展,支持作者自行接入插件,例如 **MCP**、**回调钩子**等,以便按自己的习惯和需求定制创作流程。

### 6. 后期:适配 AI 漫剧

在文字创作之外,逐步支持 AI 漫剧等更多表现形式。

---

## 当前项目状态

> ⚠️ **早期阶段**:已具备**领域模型、故事 CRUD、目录工程导入导出、全局节点索引**;AI / MCP 处于规划中。

技术栈:

| 组件 | 用途 |
|---|---|
| Rust(edition 2024) | 主语言 |
| [axum](https://github.com/tokio-rs/axum) 0.8 | Web 框架 / 路由 |
| tokio | 异步运行时 |
| serde / serde_json / serde_yaml | 序列化、JSON、YAML 配置 |
| anyhow | 错误处理 |
| tracing + tracing-appender | 结构化日志 / 按天滚动 |
| clap | 命令行 |
| ulid | 强类型、可排序 ID |
| async-openai 0.43 | AI 客户端(OpenAI 兼容,规划使用) |

### 数据模型概览

完整的模型说明见 **[`docs/故事结构化模型.md`](docs/故事结构化模型.md)**。核心约定:

- **存储用 ID,运行时用 `Arc/Weak` 直链**(前向共享、回指借用,不复制、无循环)。
- **状态是"基线 + 变更链"**(`Status.Base` + `Change` 追加/移除),不每事件存快照。
- **事件链**用 `Next(Arc)` / `Last(Weak)`;`Position` 锚定会话,便于裁剪后缀。
- **分支/版本**类 Git(`Chan` / `Branch` / `Commit`)。

| 模块 | 内容 |
|---|---|
| `model/background.rs` | 背景设定:`TimeType` / `WorldRule` / `Setting` |
| `model/time.rs` | 时间:多时间类型并行的 `TimePoint` |
| `model/space.rs` | 地点 `Place` + 连接 `PlaceLink`(命名坐标、带注释的边) |
| `model/entity.rs` | 实体 `Entity` + 状态 `Status/Change/Value` + 关系 `Relation` |
| `model/event.rs` | 事件 `Event/NormalEvent/Participant/EventChan` |
| `model/graph.rs` | 分支管理 `Chan/Branch/Commit` |
| `model/store.rs` | 可序列化存储 DTO |
| `model/story.rs` | 聚合根 `Story` + `ToRecord/FromRecord/Save/Load` |
| `core/index.rs` | 全局 `ID -> Arc<节点>` 快速定位 |

### 目录结构

```
StoryForge/
├── Cargo.toml
├── LICENSE                  # AGPL-3.0
├── Makefile
├── config.yaml              # 运行配置(server / log)
├── docs/
│   ├── 开发者须知.md
│   ├── 故事结构化模型.md
│   ├── AI与MCP规划.md
│   ├── logo.svg             # 横版 Logo(暗色背景)
│   ├── logo-light.svg       # 横版 Logo(浅色背景)
│   └── logo-icon.svg        # 图标版 Logo
└── src/
    ├── main.rs
    ├── api/                 # 表现层(HTTP)
    │   ├── mod.rs
    │   ├── router.rs
    │   ├── handler.rs
    │   └── story.rs         # 故事/实体的 CRUD 与导入导出
    ├── core/                # 基础设施
    │   ├── config.rs        # YAML 配置
    │   ├── statu.rs         # 全局 Config / Story
    │   ├── index.rs         # 全局节点索引
    │   ├── logger.rs        # 日志
    │   └── server.rs
    ├── flag/                # 命令行(pre / post)
    ├── model/               # 领域模型(见上表)
    └── runtime/             # 运行时 AI/MCP(本地 WIP,暂不提交)
```

### 快速开始

前置:Rust 工具链(edition 2024 需要 Rust 1.85+)。

```bash
cargo run -- run
```

`config.yaml`:

```yaml
server:
  host: 127.0.0.1
  port: 3000

log:
  min_level: info
  dir: log
  notify_on_error: false
  retention_days: 7
```

命令行:

```bash
cargo run -- help              # 帮助
cargo run -- run               # 启动服务
cargo run -- init-config       # 写入默认配置(会覆盖)
```

> `cargo run` 传程序参数要加 `--`。也可用 `make run`。

### 现有接口

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/` | Hello |
| GET / POST | `/config` | 读取 / 运行时修改配置 |
| POST | `/config/save` | 保存配置到文件 |
| GET / PUT | `/story` | 读取 / 更新当前故事(存储视图) |
| POST | `/story/export` | 工程导出到 `data/story/` |
| POST | `/story/import` | 从 `data/story/` 导入 |
| GET / POST | `/story/entities` | 列出 / 新增实体 |
| GET / PUT / DELETE | `/story/entities/{eid}` | 读取 / 更新 / 删除实体 |

示例:

```bash
curl http://127.0.0.1:3000/story
curl -X POST http://127.0.0.1:3000/story/entities \
  -H "Content-Type: application/json" \
  -d '{"name":"林昭","entity_type":"role","description":"主角"}'
curl -X POST http://127.0.0.1:3000/story/export
```

### 数据存储

不使用数据库,全部文件存储。工程导出目录:

```
data/story/
├── story.json          # 元信息 + 背景
├── entities/<id>.json
├── places/<id>.json
├── events/<id>.json
├── branches/<id>.json
└── rag/                # 预留给 RAG
```

`/data`、`/log`、`/dist`、`/src/runtime` 均已加入 `.gitignore`。

---

## 开发约定

- 项目使用 **Go 风格命名**(导出标识符用 PascalCase,如 `Hello`、`Event`),详见 [`docs/开发者须知.md`](docs/开发者须知.md)。
- 分层依赖方向:`main → api → core / model`,各层保持单向依赖。
- **存储用 ID,运行时用 `Arc/Weak` 直链**;避免每处持有副本。

---

## 路线图

- [x] 项目骨架(Rust + Axum + YAML 配置 + 分层)
- [x] 领域模型(背景/时间/空间/实体/事件/分支)
- [x] 故事 CRUD + 目录工程导入导出 + 全局索引
- [ ] AI 层(async-openai):Agent / 多角色
- [ ] MCP 插件(工具/资源、回调钩子)
- [ ] RAG 记忆(写入工程 `rag/`)
- [ ] 风格化写作 / 去 AI 味
- [ ] 可视化故事编排(WebUI / 拖拽)
- [ ] AI 漫剧适配

---

## 文档

- [故事结构化模型](docs/故事结构化模型.md)
- [AI 与 MCP 规划](docs/AI与MCP规划.md)
- [开发者须知](docs/开发者须知.md)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo.svg">
    <img src="docs/logo-icon.svg" alt="StoryForge" width="32" height="32">
  </picture>
</p>

---

## 许可证

本项目采用 [GNU Affero General Public License v3.0](LICENSE)(AGPL-3.0-or-later)。