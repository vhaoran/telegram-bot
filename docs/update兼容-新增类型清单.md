# UpdateKind 兼容 Bot API 10.5：新增类型清单（只列方案，不改代码）

日期：2026-12-07　状态：**已实施**（第 1、2 层一起落地，见第八节实施记录）

## 一、结论

`raw/src/types/update.rs` 现有 16 个变体 + 2 个占位变体，Bot API 10.5 的 `Update` 有 29 个键，**缺 13 个**。把这 13 个补上即可让现行 API 的所有 update 不再落到 “no variant of enum UpdateKind found in flattened data”。

补法：新增变体一律用 `RawJson`（内部就是 `serde_json::Value`）承载；每个变体上方一行注释记录“Bot API 几版新增、升级到该版本后可换强类型”。

## 二、需要新增的 13 个类型

| # | update 键 | 官方类型（10.5 schema） | 建议变体名 | 引入版本 |
|---|---|---|---|---|
| 1 | `message_reaction` | MessageReactionUpdated | `MessageReaction` | 7.0 |
| 2 | `message_reaction_count` | MessageReactionCountUpdated | `MessageReactionCount` | 7.0 |
| 3 | `business_connection` | BusinessConnection | `BusinessConnection` | 7.2 |
| 4 | `business_message` | Message | `BusinessMessage` | 7.2 |
| 5 | `edited_business_message` | Message | `EditedBusinessMessage` | 7.2 |
| 6 | `deleted_business_messages` | BusinessMessagesDeleted | `DeletedBusinessMessages` | 7.2 |
| 7 | `purchased_paid_media` | PaidMediaPurchased | `PurchasedPaidMedia` | 7.10 |
| 8 | `managed_bot` | ManagedBotUpdated | `ManagedBot` | 9.6 |
| 9 | `guest_message` | Message | `GuestMessage` | 10.0 |
| 10 | `subscription` | BotSubscriptionUpdated | `BotSubscription` | 10.2 |
| 11 | `stopped_message_generation` | MessageGenerationStopped | `StoppedMessageGeneration` | 10.3 |
| 12 | `widget_query` | WidgetQuery | `WidgetQuery` | 10.4 |
| 13 | `shared_widget_query` | SharedWidgetQuery | `SharedWidgetQuery` | 10.4 |

版本依据：7.0 / 7.2 为 reactions、business 两个批次；9.6 起各版本向 `telers-codegen/schemas/api.json` 的历史提交里逐个出现，可直接读 schema 的 `version` 字段。`purchased_paid_media` 属付费媒体回执批次（aiogram 3.13.0 / PTB 21.6 同期引入），按 7.10 记录。

现有 16 个变体（message / edited_message / channel_post / edited_channel_post / inline_query / chosen_inline_result / callback_query / shipping_query / pre_checkout_query / poll / poll_answer / my_chat_member / chat_member / chat_join_request / chat_boost / removed_chat_boost）**一个都不动**，只做追加。

## 三、可直接粘贴的变体（插在 `raw/src/types/update.rs` 第 65 行之后、`Error` 之前）

```rust
    // 注意：Bot API 7.0 新增；Value 兜底不解析，升级到 ver<7.0> 兼容后换 MessageReactionUpdated
    #[serde(rename = "message_reaction")]
    MessageReaction(RawJson),
    // 注意：Bot API 7.0 新增；Value 兜底不解析，升级到 ver<7.0> 兼容后换 MessageReactionCountUpdated
    #[serde(rename = "message_reaction_count")]
    MessageReactionCount(RawJson),
    // 注意：Bot API 7.2 新增；Value 兜底不解析，升级到 ver<7.2> 兼容后换 BusinessConnection
    #[serde(rename = "business_connection")]
    BusinessConnection(RawJson),
    // 注意：Bot API 7.2 新增；Value 兜底不解析，升级到 ver<7.2> 兼容后换 Message
    #[serde(rename = "business_message")]
    BusinessMessage(RawJson),
    // 注意：Bot API 7.2 新增；Value 兜底不解析，升级到 ver<7.2> 兼容后换 Message
    #[serde(rename = "edited_business_message")]
    EditedBusinessMessage(RawJson),
    // 注意：Bot API 7.2 新增；Value 兜底不解析，升级到 ver<7.2> 兼容后换 BusinessMessagesDeleted
    #[serde(rename = "deleted_business_messages")]
    DeletedBusinessMessages(RawJson),
    // 注意：Bot API 7.10 新增；Value 兜底不解析，升级到 ver<7.10> 兼容后换 PaidMediaPurchased
    #[serde(rename = "purchased_paid_media")]
    PurchasedPaidMedia(RawJson),
    // 注意：Bot API 9.6 新增；Value 兜底不解析，升级到 ver<9.6> 兼容后换 ManagedBotUpdated
    #[serde(rename = "managed_bot")]
    ManagedBot(RawJson),
    // 注意：Bot API 10.0 新增；Value 兜底不解析，升级到 ver<10.0> 兼容后换 Message
    #[serde(rename = "guest_message")]
    GuestMessage(RawJson),
    // 注意：Bot API 10.2 新增；Value 兜底不解析，升级到 ver<10.2> 兼容后换 BotSubscriptionUpdated
    #[serde(rename = "subscription")]
    BotSubscription(RawJson),
    // 注意：Bot API 10.3 新增；Value 兜底不解析，升级到 ver<10.3> 兼容后换 MessageGenerationStopped
    #[serde(rename = "stopped_message_generation")]
    StoppedMessageGeneration(RawJson),
    // 注意：Bot API 10.4 新增；Value 兜底不解析，升级到 ver<10.4> 兼容后换 WidgetQuery
    #[serde(rename = "widget_query")]
    WidgetQuery(RawJson),
    // 注意：Bot API 10.4 新增；Value 兜底不解析，升级到 ver<10.4> 兼容后换 SharedWidgetQuery
    #[serde(rename = "shared_widget_query")]
    SharedWidgetQuery(RawJson),
```

## 四、实测硬约束 1：`serde_json::Value` 不能直接放进 `UpdateKind`

`UpdateKind` 派生链是 `#[derive(Debug, Clone, PartialEq, PartialOrd, Deserialize)]`，而 `serde_json::Value` **没有实现 `PartialOrd`**。实测编译报错：

```
error[E0277]: can't compare `Value` with `_`
  = help: the trait `PartialOrd<_>` is not implemented for `Value`
```

两条路：

- **A（推荐）**：加 12 行包装类型，内部仍是 `serde_json::Value`，外部还能 `.0` 取原始 JSON：

```rust
/// 未解析的 update 原始报文，里面就是 serde_json::Value
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RawJson(pub serde_json::Value);

impl PartialOrd for RawJson {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(
            serde_json::to_string(&self.0).unwrap_or_default()
                .cmp(&serde_json::to_string(&other.0).unwrap_or_default()),
        )
    }
}
```

- **B**：去掉 `UpdateKind` / `Update` 的 `PartialOrd` 派生，直接写 `Value`。这是删公开 trait impl，外部 `update_a < update_b` 会编译失败，不建议。

## 五、实测硬约束 2：`#[serde(other)]` 挡不住未知键

给 `Unknown` 加 `#[serde(other)]` 后，遇到没写进枚举的键仍然报错：

```
Error("no variant of enum K found in flattened data", line: 1, column: 30)
```

也就是说“补 13 个变体”只能保证 10.5 这代不报错，10.6 新增类型还会原地复现（并因 `lib/src/stream.rs` 的 offset 只在成功后推进，仍可能死循环）。

要做到“以后任何新键都不报错”，需要把 `UpdateKind` 的 `Deserialize` 从派生改成手写：读成 `Map<String, Value>`，命中已知键就分发，没命中就落兜底变体。已在独立工程实测通过：

```
已知键: WidgetQuery(RawJson(Object {"q": String("hi")}))
未知键: Unknown("managed_bot", RawJson(Object {"x": Number(1)}))
```

骨架长这样（第 2 阶段再落地）：

```rust
impl<'de> Deserialize<'de> for UpdateKind {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let map = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let (key, value) = map.into_iter().next()
            .ok_or_else(|| D::Error::custom("update 缺少类型字段"))?;
        let raw = RawJson(value);
        Ok(match key.as_str() {
            "message" => UpdateKind::Message(serde_json::from_value(raw.0).map_err(D::Error::custom)?),
            // …其余已知键…
            _ => UpdateKind::Unknown(key, raw),
        })
    }
}
```

代价：`Unknown` 要从 `Unknown` 改成 `Unknown(String, RawJson)`，外部写成 `UpdateKind::Unknown => …` 的地方要改；不想动它的话，另加一个 `Other(String, RawJson)` 变体，`Unknown` 原样保留。

## 六、影响面与边界

- **新增变体会破坏外部穷尽 `match`**：外部若没写 `_` 分支，编译会失败。这属于编译期报错、不会静默坏，但发布说明里要写清楚。
- **`AllowedUpdate` 不受影响**：`raw/src/requests/get_updates.rs` 里只列了 9 个值，且 `allowed_updates` 默认空数组（= 服务器全推）。只有在显式传白名单时，新键才需要补进这个枚举。
- **本清单不解决另一类反序列化错误**：`Message` 内部字段的问题（基础群缺 `all_members_are_administrators`、`Message.from` 伪造 `User{id:0}`）跟 `UpdateKind` 无关，仍会报错，属另一条线。
- **测试基线**：`cargo test --workspace` 当前全绿（含 1 ignored），改完按同样命令回归；`clippy -D warnings` 的 147 条是既有问题，别当新增。

## 七、待你拍板

1. 只做第 1 层（补 13 个变体，够用到 10.5），还是连第 2 层兜底一起做（一次性断掉死循环）？
2. 兜底变体用改形状的 `Unknown(String, RawJson)`，还是新增 `Other(String, RawJson)`？
3. 包装类型叫 `RawJson` 还是 `RawUpdate`（要不要顺势加 `Deref<Target = serde_json::Value>`）？

## 八、实施记录（2026-12-07）

改动范围：`raw/src/types/update.rs` 一个文件，+178/-23 行。其余 5 个改动文件是上一阶段 edition 2021 升级的，未提交、未动。

落地内容：

1. 新增 `RawJson(pub serde_json::Value)`：手写 `PartialOrd`（按序列化文本比较）绕开 `Value` 没实现 `PartialOrd` 的约束，另加 `Deref<Target = serde_json::Value>` 方便直接取字段。
2. `UpdateKind` 追加 13 个变体，全部 `RawJson` 承载，每个上方一行“注意：Bot API X.X 新增……升级到 ver<X.X> 兼容后换 XXX”注释。
3. `Unknown` 由 unit 变体改为 `Unknown(String, RawJson)`。
4. `UpdateKind` 的 `Deserialize` 从派生改为手写：先读成 `serde_json::Map<String, Value>`，按 29 个类型键分发；没命中的键落 `Unknown`，不再返回 “no variant of enum UpdateKind found in flattened data”。随之删掉了枚举上的 `#[serde(rename = ...)]` 属性（手写 impl 下这些属性无效，映射写在 match 里）。
5. 本单元新增 `mod t` 三个用例：`widget_query_raw`（新类型能解出、字段可取）、`unknown_key_falls_back`（未知键不报错、键名与报文都保留）、`known_type_still_strong`（原有 `message` 强类型分支不受影响）。

验证结果：

- `cargo check --workspace` 通过。
- `cargo test --workspace --tests`：lib 3 passed / 1 ignored（代理）、raw 7 passed、raw/tests/update 4 passed，全绿。
- `cargo clippy --workspace --all-targets`：`update.rs` 只有既有的 `large_enum_variant` 一条，无新增告警。
- 真实报文回归（`/tmp/apicheck`，path 依赖本仓库 raw）：
  - `message_reaction` update：由 `[FAIL] no variant of enum UpdateKind found in flattened data` 变为 `[OK] MessageReaction(RawJson(...))`。
  - 私聊文本、超级群 + 10.5 新字段、付费媒体消息：仍 `[OK]`。
  - 基础群（`type:"group"`）仍 `[FAIL] missing field all_members_are_administrators` —— 属 `Chat` 解析那条线，与本次改动无关，未修。
- doctest 未跑完：`Api::stream` 的文档示例用假 token `"token"` 会一直重试，进程不退出（老行为，非本次引入）；`cargo test --doc` 的编译阶段本身是通过的。

遗留 / 注意：

- 新增变体会让外部没写 `_` 分支的穷尽 `match` 编译失败；`Unknown` 从 `UpdateKind::Unknown` 变成 `Unknown(_, _)`。同一批发布说明里要写清楚。
- `AllowedUpdate` 仍是 9 个值，显式传白名单时新键无法表达，默认（空数组）不受影响。
