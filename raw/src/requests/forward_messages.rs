use std::ops::Not;

use crate::requests::*;
use crate::types::*;

/// 批量转发消息（注意：Bot API 10.5 新增，升级到 10.5 兼容）。
///
/// 与 `forwardMessage` 的区别：一次可转发 1~100 条，同一相册内的消息会保持分组；
/// 转发出来的消息带"转发自"来源标注（`copyMessages` 则不带）。
/// 成功时返回新消息的 ID 列表。
#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize)]
#[must_use = "requests do nothing unless sent"]
pub struct ForwardMessages {
    chat_id: ChatRef,
    from_chat_id: ChatRef,
    /// 目标话题 ID（仅论坛超级群组可用）
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<Integer>,
    /// 要转发的消息 ID 列表，1~100 条，需保持原有顺序
    message_ids: Vec<MessageId>,
    #[serde(skip_serializing_if = "Not::not")]
    disable_notification: bool,
    #[serde(skip_serializing_if = "Not::not")]
    protect_content: bool,
}

impl Request for ForwardMessages {
    type Type = JsonRequestType<Self>;
    type Response = JsonIdResponse<CopyMessagesResult>;

    fn serialize(&self) -> Result<HttpRequest, Error> {
        Self::Type::serialize(RequestUrl::method("forwardMessages"), self)
    }
}

impl ForwardMessages {
    pub fn new<M, F, T>(messages: M, from: F, to: T) -> Self
    where
        M: ToMessageIds,
        F: ToChatRef,
        T: ToChatRef,
    {
        ForwardMessages {
            chat_id: to.to_chat_ref(),
            from_chat_id: from.to_chat_ref(),
            message_thread_id: None,
            message_ids: messages.to_message_ids(),
            disable_notification: false,
            protect_content: false,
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
}

/// 批量转发消息。
pub trait CanForwardMessages {
    fn forward_messages<T>(&self, to: T) -> ForwardMessages
    where
        T: ToChatRef;
}

impl<M> CanForwardMessages for M
where
    M: ToMessageIds + ToSourceChat,
{
    fn forward_messages<T>(&self, to: T) -> ForwardMessages
    where
        T: ToChatRef,
    {
        ForwardMessages::new(self.to_message_ids(), self.to_source_chat(), to)
    }
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn serialize_forward_messages() {
        let ids = vec![MessageId::new(31), MessageId::new(32), MessageId::new(33)];
        let mut request = ForwardMessages::new(
            ids,
            ChatRef::from_chat_id(ChatId::new(-1001)),
            ChatRef::from_chat_id(ChatId::new(1607)),
        );
        request.disable_notification();
        let value = serde_json::to_value(&request).unwrap();
        println!("{:#?}", value);
        assert_eq!(value["message_ids"], serde_json::json!([31, 32, 33]));
        assert_eq!(value["chat_id"], serde_json::json!(1607));
        assert_eq!(value["from_chat_id"], serde_json::json!(-1001));
        assert_eq!(value["disable_notification"], serde_json::json!(true));
        assert!(value.get("message_thread_id").is_none());
        assert!(value.get("protect_content").is_none());
        // 转发没有 remove_caption 参数
        assert!(value.get("remove_caption").is_none());
    }

    #[test]
    fn single_message_id_is_accepted() {
        // 单条 MessageId 也能直接传给批量接口，等价于一次转发一条
        let mut request = ForwardMessages::new(
            MessageId::new(9),
            ChatRef::from_chat_id(ChatId::new(-1001)),
            ChatRef::from_chat_id(ChatId::new(1607)),
        );
        request.message_thread_id(3).protect_content();
        let value = serde_json::to_value(&request).unwrap();
        println!("{:#?}", value);
        assert_eq!(value["message_ids"], serde_json::json!([9]));
        assert_eq!(value["message_thread_id"], serde_json::json!(3));
        assert_eq!(value["protect_content"], serde_json::json!(true));
    }
}
