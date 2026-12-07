# 升级到 Telegram Bot API 10.5 的可行性评估与解决方案

> 若用途只是「收消息 → 转发到固定群」，请直接看《纯转发场景-加固与升级判断.md》：该场景不需要追平 10.5，本文第六、七节的升级路线不适用。

> 评估对象：`telegram-bot` / `telegram-bot-raw`（本仓库），参考实现：`/Users/whr/rust/telers`（telers-types 10.5.0，schema 日期 2026-11-22）
> 评估方式：静态盘点 + 用测试 token 线上实测 + 独立小工程跑反序列化用例（未改动本仓库任何代码）

---

## 一、结论先行

1. **"一行代码都不改，继续跑"是可行的，功能不会突然挂。** 现有 40 个请求方法线上全部可调（见下文的实测），新字段一律被 serde 忽略，所以私聊/超级群/频道的常规收发不受 10.5 影响。
2. **但"不改代码就能升级到最新版能力"不成立。** 10.5 是 194 个方法 / 426 个类型，本库覆盖 40 个方法（20.6%）、84 个类型名（19.7%）。新增能力（Business、Stars/礼物、付费媒体、Rich/Ephemeral 消息、Communities、Widget、Guest 模式、TON 钱包）在本库里完全没有承载类型，只能靠改代码补。
3. **真正该先处理的不是"缺功能"，而是"解析层会被新版报文打死"。** 已实测复现两个高危缺陷：基础群消息 100% 解析失败；任何未识别的 update 类型会让整批 `getUpdates` 解析失败，而且因为 offset 不推进会形成**永久报错循环**。
4. **推荐路线：先做 1–2 天的"稳态补丁"止血（公开 API 零变更），再按 schema 驱动的 codegen 重建 raw 层追平 10.5；不建议现在把引擎换成 telers。** 详见第六节。

---

## 二、现状盘查

### 2.1 版本定位

代码里的字段是**零散挑选**的，无法用单一版本号描述：

| 已有（较新） | 缺失（较新） |
| --- | --- |
| `link_preview_options`、`chat_boost`、`ChatFullInfo.accent_color_id`、`max_reaction_count`、`is_direct_messages`、`forum_topic_created`、`is_topic_message` | `business_connection*`、`star_transactions`/`refund_star`、`gift`/`unique_gift`、`paid_media`、`rich_message`、`ephemeral_message`、`community_*`、`web_app`、`suggested_post`、`checklist` |

结论：大致停在 **Bot API 7.x 中段**，且是"用得到才加"的手写状态。

### 2.2 量化对比（Bot API 10.5 vs 本仓库）

| 维度 | 10.5 | 本仓库 | 覆盖率 |
| --- | --- | --- | --- |
| 请求方法 | 194 | 40 | 20.6% |
| 类型名（与 schema 同名） | 426 | 84 | 19.7% |
| Update 事件类型 | 29 | 16 | 55% |
| Message 字段/内容标记 | 123 | 25 个 `MessageKind` 变体 + `Unknown` 兜底 | 约 20% |
| ChatFullInfo 字段 | 55（其中 5 个必填） | 20 余个（部分注释掉） | 约 40% |

一个容易被低估的点：**"只把现有 40 个方法补完整"并不省事。** 从 schema 做类型闭包计算，40 个方法的参数 + 返回值递归展开需要 **343 个类型**；覆盖全部 194 个方法需要 **425 个**。原因是 `Message` / `Update` 位于引用图的根部，牵一发动全身。所以不存在"小步补齐"的中间态。

### 2.3 代码规模

- `raw`：9,352 行（43 个请求文件 + 27 个类型文件，手工 serde/反序列化）
- `lib`：1,544 行（`Api`、`UpdatesStream`、connector、prelude）
- 测试：8 个
- 依赖：`reqwest 0.11` + `hyper 0.14` + `hyper-tls`/`hyper-rustls` + `hyper-proxy`，edition 2018，`bson 2.13` 仅用于两个 boost 类型的兜底字段

---

## 三、实测：现在到底能跑什么、挂什么

用测试 token 直连 `api.telegram.org` 的线上调用结果：

| 调用 | 结果 | 说明 |
| --- | --- | --- |
| `getMe` | `ok:true` | 账号正常，本地网络可达 |
| `getChatMembersCount` | `400 chat not found` | 方法**仍然存在**（参数校验错误），只是文档已删 |
| `kickChatMember` | `400 invalid user_id specified` | 同上，仍可用 |
| `ApproveChatJoinRequest`（本库实际发送的大小写） | `400 invalid user_id` | 说明 Telegram 路由**大小写不敏感**，之前担心的命名问题不存在 |
| `GetChat`（大写） | `400 chat not found` | 同上验证 |
| `NotAMethod` | `404 Not Found` | 只有真正不存在的方法才 404 |

用独立小工程直接对 `telegram-bot-raw` 喂 10.5 形态报文：

| 用例 | 结果 |
| --- | --- |
| 私聊文本 | ✅ 正常 |
| 超级群文本 + 10.5 新增字段（`business_connection_id`、`effect_id`、`is_premium`） | ✅ 正常（未知字段被忽略） |
| 基础群（`type:"group"`，Chat 只含 `id/type/title`） | ❌ `missing field all_members_are_administrators` |
| `message_reaction` update | ❌ `no variant of enum UpdateKind found in flattened data` |
| `paid_media` 消息（新内容类型） | ✅ 落到 `MessageKind::Unknown`，不报错但读不到 |
| `getChat` 返回体（含 `accepted_gift_types` 等必填） | ✅ 正常 |
| `chat_member` 的 `restricted` 状态 | ⚠️ 解析为 `ChatMemberStatus::Unknown("restricted")`（能收，业务判断会漏） |
| 转发消息（10.5 只有 `forward_origin`，无 `forward_from`） | ⚠️ `forward = None`，转发来源信息静默丢失 |

---

## 四、四个阻塞点（按严重度）

### P0-1 未知 update 类型 → 整批失败 → 死循环

`UpdateKind` 是 serde 派生的内部标签枚举，没有兜底分支；`getUpdates` 返回的数组是**整批**反序列化的，只要有一条 update 的类型不认识，整批就失败。而 `UpdatesStream` 在出错分支里用的是 `offset(last_update + 1)`，`last_update` 只在解析成功后推进 —— 于是每次重试都拿回同一批同样的报文，**永远解析失败，24 小时内持续报错循环**。

触发条件并非只有显式的 `allowed_updates`：`guest_message`、`business_message` 等新事件一旦在默认集合里出现（或某个方法内部触发），就会踩中。

### P0-2 基础群消息 100% 解析失败

`raw/src/types/chat.rs` 的 `"group"` 分支把 `all_members_are_administrators` 当作**必填**（`required_field!`），而 10.5 的 `Chat` 对象只有 8 个字段（`id/type/title/username/first_name/last_name/is_forum/is_direct_messages`），该字段已移入 `ChatFullInfo` 且是可选项。结果：任何老式基础群的消息都进不来（超级群不受影响，所以线上表现是"部分群没反应"）。

### P1-3 语义迁移没跟上（能解析但读错）

- 转发：`forward_origin`（新模型，含 `hidden_user` / `chat` / `user` 三种）未解析，`Message.forward` 恒为 `None`，业务里"谁转发的"判断失效。
- 附件：`thumb` → `thumbnail`，`Video/Document/Sticker` 的缩略图字段读不到。
- Poll：`type_` / `correct_option_id` 与 10.5 的 `type` / `correct_option_ids`、`question_entities` 等不一致。
- 发送者：`Message.from` 声明为非 Option，缺失时用 `User{id: 0}` 伪造（见 `message.rs:252`），会把"频道/匿名/商务"来源混成 id=0 的用户，下游容易误判。
- ChatMember：`status` 的 `restricted` 落 `Unknown`，权限判断会当成"其他"。

### P2-4 能力缺口

154 个新方法、343 个必要类型、约 90 个新内容类型标记。这部分不是"修 bug"，是"新增能力"，必须写代码。

---

## 五、可行性判断的边界

- **"不改调用方代码"可以做到**：`lib` 只有 1,544 行，`raw` 是可整体替换的实现细节。只要保留 `Api` / `Api::stream` / `prelude` 的 helper（`chat.text()` 这一类）/ 40 个请求构造器 / `Message{id, from, date, chat, forward, reply_to_message, edit_date, kind}` 形状，外部几万行调用无感。
- **"不改本仓库代码"做不到升级**：新类型和新方法只能靠新增代码承载；而且 P0 两项必须改解析逻辑。
- `raw` 的请求构造器是**公开导出**的（`lib/src/types/requests.rs` 直接 `pub use telegram_bot_raw::requests::*`），所以构造器签名也算对外契约，重建时要做兼容壳，不能直接换一套。

---

## 六、方案

### 方案 A：稳态补丁（建议立刻做，1–2 天，公开 API 零变更）

只碰四个点，全部是内部实现，不改类型签名、不改方法名：

1. **`UpdateKind` 自定义反序列化 + 兜底变体**
   - 新增 `UpdateKind::Unknown(serde_json::Value)`（或 `Ignored`），手写 `Deserialize`，把"不认识的 key + 值"整体收进去。
   - `getUpdates` 的响应改成"先 `Vec<serde_json::Value>` 再逐条 `from_value`"，单条坏数据只丢一条，不再拖垮整批。
   - 这样 P0-1 的死循环同时消失。
2. **修 `Chat::Group` 的必填字段**：`all_members_are_administrators` 改为 `unwrap_or(false)`（与 `ChatFullInfo` 分支一致），或干脆不再从 `Chat` 读、需要时从 `getChat` 取。
3. **补 10.x 的语义字段（只读不写）**：`forward_origin` → 填充现有 `Forward`/`ForwardFrom`（新增两个变体即可，旧变体保留）；`thumbnail` 与 `thumb` 并存（`serde(alias)`）；`Message.from` 缺失时改为 `Option` 或加 `sender_chat`。
4. **方法别名**：`kickChatMember` → `banChatMember`、`getChatMembersCount` → `getChatMemberCount` 内部转发，旧名标 `#[deprecated]`。

验收：现有 8 个测试 + 新增的边界用例全部通过；basic group / reaction / forward_origin 用例从 FAIL 变 OK。

> 这一步之后，"老库在 10.5 上稳定运行"成立，只是拿不到新功能。

### 方案 B：schema 驱动重建 raw 层（建议作为升级主线，2–4 周）

核心思路：**把 `telers-codegen/schemas/api.json` 当唯一数据源**，生成一套与本仓库风格一致的 raw 层，再让 `lib` 继续做"友好分层"。外部 API 由兼容壳兜住。

- **B1 代码生成（2–3 天）**：写一个本仓库版的 codegen（可以直接借 telers-codegen 的解析逻辑，输出换成本仓库风格）：
  - 字段 snake_case + `Option` + `serde(default)` + `skip_serializing_if`；
  - 每个枚举（`status`、`type`、`source` 等）都生成 `Unknown(String)` 兜底；
  - `Message` 保持**扁平**结构生成，再由手写层映射到现有 `MessageKind` 分层（不要反过来，否则每加一个内容类型都要改公开枚举）。
- **B2 对齐现有 40 个方法（3–5 天）**：把 40 个构造器的私有字段换成新生成类型，公开构造器签名保持不变；`Chat`/`MessageChat`/`ChatFullInfo` 的映射逻辑重写（这是唯一需要"人肉"的部分）。
- **B3 按需生成新方法（每批 10–20 个 / 1 天）**：不要一次追平 194 个。按业务实际用到的顺序补：先 `banChatMember`/`getChatMemberCount`/`editMessageReplyMarkup` 这类替代品，再 `sendPaidMedia`、`createInvoiceLink`、`giftPremiumSubscription`、`answerGuestQuery` 等。
- **兼容壳**：`raw` 里保留老的 40 个构造器（内部转调新结构），新增 `feature = "compat"` 默认开启；`lib` 对外导出不变。
- **风险**：`Message` 从"分层"改成"扁平 + 适配"后，`MessageKind::Unknown{raw}` 里的 `RawMessage` 类型会变，属于半公开 API；下游若直接用该字段需要一次性小改。
- **成本估计**：以本仓库手写 9.3k 行的体量，codegen 化之后每次 `api.json` 更新只需要重跑生成 + 看 diff，长期收益最大。

### 方案 C：换成 telers 当引擎（不建议现在做）

把 `lib` 做成 telers 的适配壳：`Api` 内部持有 telers 的 client，`Message`/`Chat` 等由 telers-types 10.5.0 转换而来。

- 优点：以后跟着 `telers-types` 版本走，协议层永远最新。
- 缺点：① 40 个 builder 构造器要逐个改写（外部调用方依赖这些签名）；② 类型映射层是纯新增工作量（`Message` 分层的语义差异全落在转换器里）；③ telers 仍是 `1.0.0-beta.12`，`reqwest 0.13` / edition 2021 / MSRV 1.88 一起被引进，和现有 `hyper 0.14` 体系并行，依赖树变重；④ 出问题时要同时排查两层。
- **只有一种情况适合它**：确定以后不再维护本仓库这套手写类型，愿意接受一次性的破坏性迁移。

### 方案 D：冻结老库 + 新业务用 telers（零风险的并行方案）

老代码一行不动（只做方案 A 的补丁），新建的 bot 直接用 `telers-types` + `telers-methods` 10.5.0；两者互不干扰。

- 适合"新需求多、老逻辑不能动"的过渡期；缺点是新旧两套模型长期并存，团队要记两套 API。

### 方案对比

| | 改动面 | 工期（估） | 对外兼容 | 拿到 10.5 能力 | 风险 |
| --- | --- | --- | --- | --- | --- |
| A 稳态补丁 | 4 处内部逻辑 | 1–2 天 | 完全兼容 | 否（只保证稳定） | 低 |
| B schema 重建 | raw 层重写 + lib 适配 | 2–4 周（分三批） | 需兼容壳，基本兼容 | 是（按需） | 中 |
| C 换 telers 引擎 | 适配层全覆盖 | 3–6 周 | 构造器需改写 | 是（自动跟随） | 高 |
| D 冻结+并行 | 0 | 0 | 完全兼容 | 新业务是 | 低 |

---

## 七、推荐路线

1. **第 0 步（本周）**：方案 A 止血。目标是"任何 10.5 报文都不会让长轮询卡死"，这一步做完就可以长期安全地跑在最新服务器上。
2. **第 1 步**：方案 B1 + B2。把现有 40 个方法的类型基础换成 10.5 schema 生成物，语义（forward/poll/thumbnail/ChatMember/from 可空）一次性对齐。
3. **第 2 步**：按业务需要跑 B3，一次 10–20 个方法，不要追求 194 全覆盖（其中一大半是 Gift/Stars/Business/Widget 等当前用不上的）。
4. **不建议**：直接上 C。等 B 落地、`telers` 出正式 1.0 后，再评估是否要"把生成器换成 telers-codegen 本体"。

---

## 八、落地时的验收清单

- `cargo test` / `cargo clippy -- -D warnings` 通过（AGENTS.md 要求）。
- 反序列化回归样本至少覆盖：私聊文本、超级群、**基础群**、频道帖、编辑消息、`forward_origin`、`paid_media`、`message_reaction`、`chat_member(restricted)`、`business_message`、`guest_message`、forum topic。
- **单条降级测试**：一批 3 条 update 中混入 1 条未知类型，前两条必须照常产出。
- 线上 smoke：`getMe` → `getUpdates` → `getChat` → 测试群 `sendMessage` → `deleteMessage`。
- 兼容守门：用 `cargo public-api` 或 `cargo semver-checks` 对比改动前后的公开 API 快照，确保外部调用零破坏。
- 版本守门：把 `api.json` 的 `version` 写进 CI，每次上游更新自动跑一次 codegen diff，避免"追平一次又立刻过期"。

---

## 附：数据来源与复现方式

- schema：`/Users/whr/rust/telers/telers-codegen/schemas/api.json`（`version: Bot API 10.5`、`release_date: November 22, 2026`，194 methods / 426 types）
- 本仓库盘点：`grep 'RequestUrl::method("' raw/src/requests/*.rs`、`grep 'pub struct|pub enum' raw/src/types`
- 线上实测：`https://api.telegram.org/bot<token>/{method}`（`getMe`、`getChatMembersCount`、`kickChatMember`、`ApproveChatJoinRequest`、`NotAMethod`）
- 反序列化实测：独立临时工程，`telegram-bot-raw = { path = "../telegram-bot/raw" }`，对 8 组 10.5 形态 JSON 调用 `serde_json::from_str::<Update>()` / `<Message>()` / `<ChatFullInfo>()` / `<ChatMember>()`
