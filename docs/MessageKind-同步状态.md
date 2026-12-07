# MessageKind 同步状态核对（对照 Bot API 10.5）

日期：2026-12-07　状态：只核对，未改代码

## 一、结论

**不同步，差距很大。** Bot API 10.5 的 `Message` 共 123 个字段，去掉 42 个元数据字段后，内容/事件类共 81 个；`MessageKind` 只覆盖 24 个，**缺 57 个**。其中 46 个是 9.4 及更早的老字段——不是没跟上 10.x，是长期没跟上。

好消息是：这些缺口**不会造成反序列化报错**，没识别的消息统一落 `MessageKind::Unknown { raw: RawMessage }`。坏消息是 `RawMessage` 只建模了 42 个字段（另有 `game` 那一行被注释掉了），其余 JSON 键被 serde 静默丢弃，所以连原始报文里也拿不到这些新字段。

## 二、现有实现方式

`MessageKind` 不是按 JSON 键名分发的，而是按“字段是否存在”判断：`if let Some(text) = raw.text`、`maybe_field!(audio, Audio)` 这种顺序试探，最后 `make_message(MessageKind::Unknown { raw })` 兜底。`Message` 和 `ChannelPost` 各有一份同样的分发逻辑（`message.rs` 第 375–459 行 / 第 535–618 行），要改得两处一起改。

## 三、已覆盖的 24 类

| 字段 | MessageKind 变体 |
|---|---|
| `text` | `Text` |
| `audio` | `Audio` |
| `document` | `Document` |
| `photo` | `Photo` |
| `sticker` | `Sticker` |
| `video` | `Video` |
| `animation` | `Animation` |
| `voice` | `Voice` |
| `video_note` | `VideoNote` |
| `contact` | `Contact` |
| `location` | `Location` |
| `poll` | `Poll` |
| `venue` | `Venue` |
| `new_chat_members` | `NewChatMembers` |
| `left_chat_member` | `LeftChatMember` |
| `new_chat_title` | `NewChatTitle` |
| `new_chat_photo` | `NewChatPhoto` |
| `delete_chat_photo` | `DeleteChatPhoto` |
| `group_chat_created` | `GroupChatCreated` |
| `supergroup_chat_created` | `SupergroupChatCreated` |
| `channel_chat_created` | `ChannelChatCreated` |
| `migrate_to_chat_id` | `MigrateToChatId` |
| `migrate_from_chat_id` | `MigrateFromChatId` |
| `pinned_message` | `PinnedMessage` |

## 四、缺失的 57 项（按引入版本分批）

| 字段 | 官方类型 | 引入版本 | 仓库有同名类型 | 类别 |
|---|---|---|---|---|
| `boost_added` | ChatBoostAdded | 9.4 及更早 | — | 事件 |
| `chat_background_set` | ChatBackground | 9.4 及更早 | — | 事件 |
| `chat_owner_changed` | ChatOwnerChanged | 9.4 及更早 | — | 事件 |
| `chat_owner_left` | ChatOwnerLeft | 9.4 及更早 | — | 事件 |
| `chat_shared` | ChatShared | 9.4 及更早 | — | 内容 |
| `checklist` | Checklist | 9.4 及更早 | — | 内容 |
| `checklist_tasks_added` | ChecklistTasksAdded | 9.4 及更早 | — | 事件 |
| `checklist_tasks_done` | ChecklistTasksDone | 9.4 及更早 | — | 事件 |
| `connected_website` | String | 9.4 及更早 | — | 内容 |
| `dice` | Dice | 9.4 及更早 | — | 内容 |
| `direct_message_price_changed` | DirectMessagePriceChanged | 9.4 及更早 | — | 事件 |
| `forum_topic_closed` | ForumTopicClosed | 9.4 及更早 | — | 事件 |
| `forum_topic_created` | ForumTopicCreated | 9.4 及更早 | `ForumTopicCreated` | 事件 |
| `forum_topic_edited` | ForumTopicEdited | 9.4 及更早 | — | 事件 |
| `forum_topic_reopened` | ForumTopicReopened | 9.4 及更早 | — | 事件 |
| `game` | Game | 9.4 及更早 | — | 内容 |
| `general_forum_topic_hidden` | GeneralForumTopicHidden | 9.4 及更早 | — | 事件 |
| `general_forum_topic_unhidden` | GeneralForumTopicUnhidden | 9.4 及更早 | — | 事件 |
| `gift` | GiftInfo | 9.4 及更早 | — | 内容 |
| `gift_upgrade_sent` | GiftInfo | 9.4 及更早 | — | 内容 |
| `giveaway` | Giveaway | 9.4 及更早 | — | 事件 |
| `giveaway_completed` | GiveawayCompleted | 9.4 及更早 | — | 事件 |
| `giveaway_created` | GiveawayCreated | 9.4 及更早 | — | 事件 |
| `giveaway_winners` | GiveawayWinners | 9.4 及更早 | — | 事件 |
| `invoice` | Invoice | 9.4 及更早 | — | 内容 |
| `message_auto_delete_timer_changed` | MessageAutoDeleteTimerChanged | 9.4 及更早 | — | 事件 |
| `paid_media` | PaidMediaInfo | 9.4 及更早 | — | 内容 |
| `paid_message_price_changed` | PaidMessagePriceChanged | 9.4 及更早 | — | 事件 |
| `passport_data` | PassportData | 9.4 及更早 | — | 内容 |
| `proximity_alert_triggered` | ProximityAlertTriggered | 9.4 及更早 | — | 事件 |
| `refunded_payment` | RefundedPayment | 9.4 及更早 | — | 内容 |
| `story` | Story | 9.4 及更早 | — | 内容 |
| `successful_payment` | SuccessfulPayment | 9.4 及更早 | — | 内容 |
| `suggested_post_approval_failed` | SuggestedPostApprovalFailed | 9.4 及更早 | — | 事件 |
| `suggested_post_approved` | SuggestedPostApproved | 9.4 及更早 | — | 事件 |
| `suggested_post_declined` | SuggestedPostDeclined | 9.4 及更早 | — | 事件 |
| `suggested_post_paid` | SuggestedPostPaid | 9.4 及更早 | — | 事件 |
| `suggested_post_refunded` | SuggestedPostRefunded | 9.4 及更早 | — | 事件 |
| `unique_gift` | UniqueGiftInfo | 9.4 及更早 | — | 内容 |
| `users_shared` | UsersShared | 9.4 及更早 | — | 内容 |
| `video_chat_ended` | VideoChatEnded | 9.4 及更早 | — | 事件 |
| `video_chat_participants_invited` | VideoChatParticipantsInvited | 9.4 及更早 | — | 事件 |
| `video_chat_scheduled` | VideoChatScheduled | 9.4 及更早 | — | 事件 |
| `video_chat_started` | VideoChatStarted | 9.4 及更早 | — | 事件 |
| `web_app_data` | WebAppData | 9.4 及更早 | — | 内容 |
| `write_access_allowed` | WriteAccessAllowed | 9.4 及更早 | — | 事件 |
| `managed_bot_created` | ManagedBotCreated | 9.6 | — | 事件 |
| `poll_option_added` | PollOptionAdded | 9.6 | — | 事件 |
| `poll_option_deleted` | PollOptionDeleted | 9.6 | — | 事件 |
| `live_photo` | LivePhoto | 10.0 | — | 内容 |
| `rich_message` | RichMessage | 10.1 | — | 内容 |
| `community_chat_added` | CommunityChatAdded | 10.2 | — | 事件 |
| `community_chat_removed` | CommunityChatRemoved | 10.2 | — | 事件 |
| `community_chat_joined` | CommunityChatJoined | 10.3 | — | 事件 |
| `paid_messages_waived` | PaidMessagesWaived | 10.4 | — | 事件 |
| `ton_wallet_transfer` | TonWalletTransfer | 10.4 | — | 内容 |
| `widget` | Widget | 10.4 | — | 内容 |

按批次汇总：9.4 及更早 46 个，9.6 3 个（`managed_bot_created`、`poll_option_added`、`poll_option_deleted`），10.0 1 个（`live_photo`），10.1 1 个（`rich_message`），10.2 2 个（`community_chat_added/removed`），10.3 1 个（`community_chat_joined`），10.4 3 个（`widget`、`paid_messages_waived`、`ton_wallet_transfer`）。

其中 **内容类 20 个**（直接影响转发与展示）：`rich_message`、`live_photo`、`paid_media`、`story`、`widget`、`checklist`、`dice`、`game`、`invoice`、`successful_payment`、`refunded_payment`、`users_shared`、`chat_shared`、`gift`、`unique_gift`、`gift_upgrade_sent`、`connected_website`、`passport_data`、`ton_wallet_transfer`、`web_app_data`；**其余 37 个是聊天/服务事件**（论坛话题、视频聊天、giveaway、suggested post、社区变更、poll 选项增删等）。

## 五、还有两类“半覆盖”问题

- `caption` / `caption_entities` 只在 audio、document、photo、video、animation 五个分支里取值；`paid_media`、`sticker`、`voice`、`video_note` 等分支即使报文里带说明文字也会丢。

- `media_group_id` 只在上面四个分支里取，其他分支丢弃。

- `Message` 结构本身只有 11 个字段（id、from、date、chat、forward、reply_to_message、edit_date、kind、message_thread_id、is_topic_message、forum_topic_created），`has_protected_content`、`media_group_id`、`caption` 之类在结构上没有落点，只能靠 `kind` 分支顺手带出来。

## 六、与最新版是否一致

不一致，且不是“差几个新类型”，是“内容类缺 3/4”。具体表现：

1. 10.x 新内容：`rich_message`（10.1）、`live_photo`（10.0）、`widget`（10.4）、`ton_wallet_transfer`（10.4）全部落 `Unknown`。

2. 8.x/9.x 的礼物、付费媒体、checklist、story 也全部落 `Unknown`。

3. 服务消息里 `forum_topic_created` 有独立结构，但没有对应 `MessageKind` 变体：数据能从 `message.forum_topic_created` 顶层字段拿到，可凡是按 `MessageKind` 分支写的代码都看不见它。

## 七、如果要补，建议的落法（本轮不动代码）

1. 先把 20 个内容类补齐，优先级按“转发/展示是否受影响”排：`paid_media`、`story`、`checklist`、`widget`、`rich_message`、`live_photo`、`game`、`dice`、`invoice`/`successful_payment`/`refunded_payment`、`users_shared`/`chat_shared`、`gift` 三兄弟、`ton_wallet_transfer`、`connected_website`、`passport_data`、`web_app_data`。

2. 事件类可以批量用 `serde_json::Value` 兜（沿用 `UpdateKind` 那套 `RawJson`），不必逐个建模结构体。

3. `MessageKind::Unknown { raw: RawMessage }` 建议改成能带原始 JSON 的形状（例如 `Unknown { key: String, raw: serde_json::Value }`），否则补之前的所有新字段都是“看不见”的。这是公开枚举的形状变化，要一起评估。

4. 补 `game` 时注意 `RawMessage` 里那行是注释掉的（`// pub game: Option<Game>`），要同时放开字段和分发。

## 八、版本数据的来源与可信度

9.6 以后的批次直接来自 `telers-codegen/schemas/api.json` 的历史提交，每条都能对上 schema 的 `version` 字段；9.4 及更早的 46 个只能记到“9.4 及更早”，因为该仓库的 schema 快照从 9.4 才开始，要精确到具体版本得逐条查官方 changelog。
