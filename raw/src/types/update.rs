use std::ops::Deref;

use serde::de::{Deserialize, Deserializer, Error as DeError};
use serde::ser::{Serialize, Serializer};

use crate::types::*;
use crate::ChatJoinRequest;
use crate::types::chat_boost::ChatBoostUpdate;
use crate::types::chat_boost_removed::ChatBoostRemoved;

/// This object represents an incoming update.
#[derive(Debug, Clone, PartialEq, PartialOrd, Deserialize)]
pub struct Update {
    /// The update‘s unique identifier. Update identifiers start from a certain
    /// positive number and increase sequentially.
    #[serde(rename = "update_id")]
    pub id: Integer,
    /// Kind of the incoming update.
    #[serde(flatten)]
    pub kind: UpdateKind,
}

/// 未建模 update 的原始报文，内部就是 `serde_json::Value`。
///
/// 新增类型先用它兜住、不参与解析，避免一条没见过的报文把整批 update 打挂。
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RawJson(pub serde_json::Value);

impl Deref for RawJson {
    type Target = serde_json::Value;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// `serde_json::Value` 没有实现 `PartialOrd`，而 `UpdateKind` 派生了它，
// 所以这里按序列化后的文本比较，只为满足派生约束，实际业务不会用它排序。
impl PartialOrd for RawJson {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(
            serde_json::to_string(&self.0)
                .unwrap_or_default()
                .cmp(&serde_json::to_string(&other.0).unwrap_or_default()),
        )
    }
}

// 允许把原始 JSON 直接塞进请求（例如 sendRichMessage 的 rich_message 字段）。
impl Serialize for RawJson {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl From<serde_json::Value> for RawJson {
    fn from(value: serde_json::Value) -> Self {
        RawJson(value)
    }
}


/// Kind of the incoming update.
///
/// 反序列化是手写的（见文件末尾的 `impl Deserialize`）：先读成 JSON map，
/// 按类型键分发；没见过的键落进 `Unknown` 兜底，不再返回 “no variant found”。
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum UpdateKind {
    /// New incoming message of any kind — text, photo, sticker, etc.
    Message(Message),
    /// New version of a message that is known to the bot and was edited
    EditedMessage(Message),
    /// New incoming channel post of any kind — text, photo, sticker, etc.
    ChannelPost(ChannelPost),
    /// New version of a channel post that is known to the bot and was edited
    EditedChannelPost(ChannelPost),
    // 注意：Bot API 7.2 新增；Value 兜底不解析，升级到 ver<7.2> 兼容后换 BusinessConnection
    BusinessConnection(RawJson),
    // 注意：Bot API 7.2 新增；Value 兜底不解析，升级到 ver<7.2> 兼容后换 Message
    BusinessMessage(RawJson),
    // 注意：Bot API 7.2 新增；Value 兜底不解析，升级到 ver<7.2> 兼容后换 Message
    EditedBusinessMessage(RawJson),
    // 注意：Bot API 7.2 新增；Value 兜底不解析，升级到 ver<7.2> 兼容后换 BusinessMessagesDeleted
    DeletedBusinessMessages(RawJson),
    // 注意：Bot API 10.0 新增；Value 兜底不解析，升级到 ver<10.0> 兼容后换 Message
    GuestMessage(RawJson),
    // 注意：Bot API 7.0 新增；Value 兜底不解析，升级到 ver<7.0> 兼容后换 MessageReactionUpdated
    MessageReaction(RawJson),
    // 注意：Bot API 7.0 新增；Value 兜底不解析，升级到 ver<7.0> 兼容后换 MessageReactionCountUpdated
    MessageReactionCount(RawJson),
    InlineQuery(InlineQuery),
    /// The result of an inline query that was chosen by a user and sent to their chat partner. Please see our documentation on the feedback collecting for details on how to enable these updates for your bot.
    ChosenInlineResult(ChosenInlineResult),
    CallbackQuery(CallbackQuery),
    // 注意：Bot API 10.4 新增；Value 兜底不解析，升级到 ver<10.4> 兼容后换 WidgetQuery
    WidgetQuery(RawJson),
    // 注意：Bot API 10.4 新增；Value 兜底不解析，升级到 ver<10.4> 兼容后换 SharedWidgetQuery
    SharedWidgetQuery(RawJson),
    /// New incoming shipping query. Only for invoices with flexible price
    ShippingQuery(ShippingQuery),
    /// New incoming pre-checkout query. Contains full information about checkout
    PreCheckoutQuery(PreCheckoutQuery),
    // 注意：Bot API 7.10 新增；Value 兜底不解析，升级到 ver<7.10> 兼容后换 PaidMediaPurchased
    PurchasedPaidMedia(RawJson),
    /// New poll state. Bots receive only updates about stopped polls and polls, which are sent by the bot
    Poll(Poll),
    /// A user changed their answer in a non-anonymous poll. Bots receive new votes only in polls that were sent by the bot itself
    PollAnswer(PollAnswer),
    /// The bot's chat member status was updated in a chat. For private chats, this update is received only when the bot is blocked or unblocked by the user.
    MyChatMember(ChatMemberUpdate),
    /// A chat member's status was updated in a chat. The bot must be an administrator in the chat and must explicitly specify “chat_member” in the list of allowed_updates to receive these updates.
    ChatMember(ChatMemberUpdate),
    //add by whr
    ChatJoinRequest(ChatJoinRequest),
    //----add by whr---------------------------------
    ChatBoost(ChatBoostUpdate),
    RemovedChatBoost(ChatBoostRemoved),
    // 注意：Bot API 9.6 新增；Value 兜底不解析，升级到 ver<9.6> 兼容后换 ManagedBotUpdated
    ManagedBot(RawJson),
    // 注意：Bot API 10.2 新增；Value 兜底不解析，升级到 ver<10.2> 兼容后换 BotSubscriptionUpdated
    BotSubscription(RawJson),
    // 注意：Bot API 10.3 新增；Value 兜底不解析，升级到 ver<10.3> 兼容后换 MessageGenerationStopped
    StoppedMessageGeneration(RawJson),

    #[doc(hidden)]
    Error(String),
    /// 本仓库还没建模的 update 类型，键名和原始报文都留着，方便上层自行处理
    #[doc(hidden)]
    Unknown(String, RawJson),
}

impl<'de> Deserialize<'de> for UpdateKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // 先整体读成 JSON map 再按类型键分发：未知键不再报错，而是落进兜底
        let map = serde_json::Map::<String, serde_json::Value>::deserialize(deserializer)?;
        let (key, value) = match map.into_iter().next() {
            Some(kv) => kv,
            None => return Err(DeError::custom("update 里没有任何类型字段")),
        };

        Ok(match key.as_str() {
            "message" => UpdateKind::Message(serde_json::from_value(value).map_err(DeError::custom)?),
            "edited_message" => UpdateKind::EditedMessage(serde_json::from_value(value).map_err(DeError::custom)?),
            "channel_post" => UpdateKind::ChannelPost(serde_json::from_value(value).map_err(DeError::custom)?),
            "edited_channel_post" => UpdateKind::EditedChannelPost(serde_json::from_value(value).map_err(DeError::custom)?),
            "business_connection" => UpdateKind::BusinessConnection(RawJson(value)),
            "business_message" => UpdateKind::BusinessMessage(RawJson(value)),
            "edited_business_message" => UpdateKind::EditedBusinessMessage(RawJson(value)),
            "deleted_business_messages" => UpdateKind::DeletedBusinessMessages(RawJson(value)),
            "guest_message" => UpdateKind::GuestMessage(RawJson(value)),
            "message_reaction" => UpdateKind::MessageReaction(RawJson(value)),
            "message_reaction_count" => UpdateKind::MessageReactionCount(RawJson(value)),
            "inline_query" => UpdateKind::InlineQuery(serde_json::from_value(value).map_err(DeError::custom)?),
            "chosen_inline_result" => UpdateKind::ChosenInlineResult(serde_json::from_value(value).map_err(DeError::custom)?),
            "callback_query" => UpdateKind::CallbackQuery(serde_json::from_value(value).map_err(DeError::custom)?),
            "widget_query" => UpdateKind::WidgetQuery(RawJson(value)),
            "shared_widget_query" => UpdateKind::SharedWidgetQuery(RawJson(value)),
            "shipping_query" => UpdateKind::ShippingQuery(serde_json::from_value(value).map_err(DeError::custom)?),
            "pre_checkout_query" => UpdateKind::PreCheckoutQuery(serde_json::from_value(value).map_err(DeError::custom)?),
            "purchased_paid_media" => UpdateKind::PurchasedPaidMedia(RawJson(value)),
            "poll" => UpdateKind::Poll(serde_json::from_value(value).map_err(DeError::custom)?),
            "poll_answer" => UpdateKind::PollAnswer(serde_json::from_value(value).map_err(DeError::custom)?),
            "my_chat_member" => UpdateKind::MyChatMember(serde_json::from_value(value).map_err(DeError::custom)?),
            "chat_member" => UpdateKind::ChatMember(serde_json::from_value(value).map_err(DeError::custom)?),
            "chat_join_request" => UpdateKind::ChatJoinRequest(serde_json::from_value(value).map_err(DeError::custom)?),
            "chat_boost" => UpdateKind::ChatBoost(serde_json::from_value(value).map_err(DeError::custom)?),
            "removed_chat_boost" => UpdateKind::RemovedChatBoost(serde_json::from_value(value).map_err(DeError::custom)?),
            "managed_bot" => UpdateKind::ManagedBot(RawJson(value)),
            "subscription" => UpdateKind::BotSubscription(RawJson(value)),
            "stopped_message_generation" => UpdateKind::StoppedMessageGeneration(RawJson(value)),
            _ => UpdateKind::Unknown(key.clone(), RawJson(value)),
        })
    }
}

#[cfg(test)]
mod t {
    use super::*;

    /// 新增但还没建模的类型：能解析出变体，原始字段还拿得到
    #[test]
    fn widget_query_raw() {
        let update: Update =
            serde_json::from_str(r#"{"update_id":1,"widget_query":{"id":"w1","user_id":42}}"#)
                .unwrap();
        println!("{:#?}", update);
        match update.kind {
            UpdateKind::WidgetQuery(raw) => {
                assert_eq!(raw.0["id"], serde_json::json!("w1"));
                assert_eq!(raw.0["user_id"], serde_json::json!(42));
            }
            other => panic!("解析成了 {:?}", other),
        }
    }

    /// 完全没见过的键：不报错，键名和报文都保留
    #[test]
    fn unknown_key_falls_back() {
        let update: Update =
            serde_json::from_str(r#"{"update_id":2,"something_new":{"x":1}}"#).unwrap();
        println!("{:#?}", update);
        match update.kind {
            UpdateKind::Unknown(key, raw) => {
                assert_eq!(key, "something_new");
                assert_eq!(raw.0["x"], serde_json::json!(1));
            }
            other => panic!("解析成了 {:?}", other),
        }
    }

    /// 原有的强类型分支不受影响
    #[test]
    fn known_type_still_strong() {
        let update: Update = serde_json::from_str(
            r#"{"update_id":3,"message":{"message_id":7,"date":0,"chat":{"id":9,"type":"private","first_name":"B"},"from":{"id":42,"is_bot":false,"first_name":"A"},"text":"hi"}}"#,
        )
        .unwrap();
        println!("{:#?}", update);
        match update.kind {
            UpdateKind::Message(message) => assert_eq!(Integer::from(message.id), 7),
            other => panic!("解析成了 {:?}", other),
        }
    }
}
