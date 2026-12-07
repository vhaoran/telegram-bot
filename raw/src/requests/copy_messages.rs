use std::ops::Not;

use crate::requests::*;
use crate::types::*;

/// 批量复制消息（注意：Bot API 10.5 新增，升级到 10.5 兼容）。
///
/// 与 `copyMessage` 的区别：一次可复制 1~100 条，且同一相册（album）内的消息
/// 会保持分组，不会被拆成散条。返回复制后新消息的 ID 列表。
#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize)]
#[must_use = "requests do nothing unless sent"]
pub struct CopyMessages {
    chat_id: ChatRef,
    from_chat_id: ChatRef,
    /// 目标话题 ID（仅论坛超级群组可用）
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<Integer>,
    /// 要复制的消息 ID 列表，1~100 条，需保持原有顺序
    message_ids: Vec<MessageId>,
    #[serde(skip_serializing_if = "Not::not")]
    disable_notification: bool,
    #[serde(skip_serializing_if = "Not::not")]
    protect_content: bool,
    /// 传 true 时连说明文字（caption）一起丢弃
    #[serde(skip_serializing_if = "Not::not")]
    remove_caption: bool,
}

/// 官方 MessageId 对象：`{"message_id": 123}`。
///
/// 注意：它与库里的 `MessageId`（只是一个整数包装）不同，`message_ids` 数组里装的是这种对象。
#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct MessageIdObject {
    pub message_id: Integer,
}

/// 批量复制 / 转发消息的成功响应。
///
/// 注意：Telegram 文档写的是"返回 MessageId 数组"，实测报文是裸数组
/// `[{"message_id":2395},{"message_id":2396}]`，但为了容错，两种形态都能解析：
/// 既有这种裸数组，也有 `{"message_ids": [...]}` 的对象形式。
#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize)]
pub struct CopyMessagesResult {
    pub message_ids: Vec<MessageIdObject>,
}

/// 反序列化中转：兼容裸数组与 `{message_ids: [...]}` 两种形态
#[derive(Deserialize)]
#[serde(untagged)]
enum CopyMessagesResultRepr {
    List(Vec<MessageIdObject>),
    Wrapped { message_ids: Vec<MessageIdObject> },
}

impl<'de> serde::Deserialize<'de> for CopyMessagesResult {
    fn deserialize<D>(deserializer: D) -> Result<CopyMessagesResult, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let repr = <CopyMessagesResultRepr as serde::Deserialize>::deserialize(deserializer)?;
        let message_ids = match repr {
            CopyMessagesResultRepr::List(list) => list,
            CopyMessagesResultRepr::Wrapped { message_ids } => message_ids,
        };
        Ok(CopyMessagesResult { message_ids })
    }
}

impl CopyMessagesResult {
    /// 取出纯整数形式的 `MessageId` 列表，方便直接再传回批量接口
    pub fn to_message_id_refs(&self) -> Vec<MessageId> {
        self.message_ids
            .iter()
            .map(|item| MessageId::new(item.message_id))
            .collect()
    }
}

impl Request for CopyMessages {
    type Type = JsonRequestType<Self>;
    type Response = JsonIdResponse<CopyMessagesResult>;

    fn serialize(&self) -> Result<HttpRequest, Error> {
        Self::Type::serialize(RequestUrl::method("copyMessages"), self)
    }
}

impl CopyMessages {
    pub fn new<M, F, T>(messages: M, from: F, to: T) -> Self
    where
        M: ToMessageIds,
        F: ToChatRef,
        T: ToChatRef,
    {
        CopyMessages {
            chat_id: to.to_chat_ref(),
            from_chat_id: from.to_chat_ref(),
            message_thread_id: None,
            message_ids: messages.to_message_ids(),
            disable_notification: false,
            protect_content: false,
            remove_caption: false,
        }
    }

    pub fn message_thread_id(&mut self, message_thread_id: Integer) -> &mut Self {
        self.message_thread_id = Some(message_thread_id);
        self
    }

    pub fn disable_notification(&mut self) -> &mut Self {
        self.disable_notification = true;
        self
    }

    pub fn protect_content(&mut self) -> &mut Self {
        self.protect_content = true;
        self
    }

    pub fn remove_caption(&mut self) -> &mut Self {
        self.remove_caption = true;
        self
    }
}

/// 批量复制消息。
pub trait CanCopyMessages {
    fn copy_messages<T>(&self, to: T) -> CopyMessages
    where
        T: ToChatRef;
}

impl<M> CanCopyMessages for M
where
    M: ToMessageIds + ToSourceChat,
{
    fn copy_messages<T>(&self, to: T) -> CopyMessages
    where
        T: ToChatRef,
    {
        CopyMessages::new(self.to_message_ids(), self.to_source_chat(), to)
    }
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn serialize_copy_messages() {
        let ids = vec![MessageId::new(11), MessageId::new(12)];
        let request = CopyMessages::new(
            ids,
            ChatRef::from_chat_id(ChatId::new(-1001)),
            ChatRef::from_chat_id(ChatId::new(1607)),
        );
        let value = serde_json::to_value(&request).unwrap();
        println!("{:#?}", value);
        assert_eq!(value["message_ids"], serde_json::json!([11, 12]));
        assert_eq!(value["chat_id"], serde_json::json!(1607));
        assert_eq!(value["from_chat_id"], serde_json::json!(-1001));
        // 未开启的可选参数不应出现在请求体里，避免 Telegram 报类型错误
        assert!(value.get("message_thread_id").is_none());
        assert!(value.get("remove_caption").is_none());
        assert!(value.get("protect_content").is_none());
    }

    #[test]
    fn serialize_copy_messages_flags() {
        let ids = vec![MessageId::new(11)];
        let mut request = CopyMessages::new(
            ids,
            ChatRef::from_chat_id(ChatId::new(-1001)),
            ChatRef::from_chat_id(ChatId::new(1607)),
        );
        request
            .message_thread_id(5)
            .disable_notification()
            .protect_content()
            .remove_caption();
        let value = serde_json::to_value(&request).unwrap();
        println!("{:#?}", value);
        assert_eq!(value["message_thread_id"], serde_json::json!(5));
        assert_eq!(value["disable_notification"], serde_json::json!(true));
        assert_eq!(value["protect_content"], serde_json::json!(true));
        assert_eq!(value["remove_caption"], serde_json::json!(true));
    }

    #[test]
    fn response_parses_message_ids() {
        // 实测响应是裸数组，元素是 {"message_id": ...} 对象
        let result: CopyMessagesResult =
            serde_json::from_value(serde_json::json!([{"message_id": 2377}, {"message_id": 2378}]))
                .unwrap();
        println!("{:#?}", result);
        assert_eq!(result.to_message_id_refs(), vec![MessageId::new(2377), MessageId::new(2378)]);

        // 也兼容文档里可能出现的 {"message_ids": [...]} 包装形式
        let wrapped: CopyMessagesResult = serde_json::from_value(serde_json::json!({
            "message_ids": [{"message_id": 2395}]
        }))
        .unwrap();
        assert_eq!(wrapped.to_message_id_refs(), vec![MessageId::new(2395)]);
    }
}
