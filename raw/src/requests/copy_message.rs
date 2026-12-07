use std::ops::Not;

use crate::requests::*;
use crate::types::*;

/// Use this method to forward messages of any kind.
#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize)]
#[must_use = "requests do nothing unless sent"]
pub struct CopyMessage {
    chat_id: ChatRef,
    from_chat_id: ChatRef,
    #[serde(skip_serializing_if = "Not::not")]
    disable_notification: bool,
    message_id: MessageId,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct CopyMessageResult {
    pub message_id: Integer,
}

impl Request for CopyMessage {
    type Type = JsonRequestType<Self>;
    // type Response = JsonIdResponse<serde_json::Value>;
    type Response = JsonIdResponse<CopyMessageResult>;

    fn serialize(&self) -> Result<HttpRequest, Error> {
        Self::Type::serialize(RequestUrl::method("copyMessage"), self)
    }
}

impl CopyMessage {
    pub fn new<M, F, T>(message: M, from: F, to: T) -> Self
    where
        M: ToMessageId,
        F: ToChatRef,
        T: ToChatRef,
    {
        CopyMessage {
            chat_id: to.to_chat_ref(),
            from_chat_id: from.to_chat_ref(),
            disable_notification: false,
            message_id: message.to_message_id(),
            reply_markup: None,
        }
    }

    pub fn disable_notification(&mut self) -> &mut Self {
        self.disable_notification = true;
        self
    }

    pub fn reply_markup<R>(&mut self, reply_markup: R) -> &mut Self
    where
        R: Into<ReplyMarkup>,
    {
        self.reply_markup = Some(reply_markup.into());
        self
    }
}

/// Forward message.
pub trait CanCopyMessage {
    fn copy<T>(&self, to: T) -> CopyMessage
    where
        T: ToChatRef;
}

impl<M> CanCopyMessage for M
where
    M: ToMessageId + ToSourceChat,
{
    fn copy<T>(&self, to: T) -> CopyMessage
    where
        T: ToChatRef,
    {
        CopyMessage::new(self.to_message_id(), self.to_source_chat(), to)
    }
}

#[cfg(test)]
mod t {
    use super::*;

    /// 复制消息时带上 inline 键盘，确认 reply_markup 进了请求体
    #[test]
    fn copy_with_inline_keyboard() {
        let mut req = CopyMessage::new(MessageId::new(30112), ChatId::new(-100), ChatId::new(1607726842));
        req.reply_markup(vec![vec![
            InlineKeyboardButton::url("打开", "https://example.com"),
            InlineKeyboardButton::callback("点我", "cb_data"),
        ]]);
        let body = serde_json::to_string(&req).expect("序列化失败");
        println!("{}", body);
        assert!(body.contains(r#""reply_markup""#), "reply_markup 没进 body");
        assert!(body.contains(r#""inline_keyboard""#), "inline_keyboard 没进 body");
        assert!(body.contains("https://example.com"), "url 按钮丢了");
        assert!(body.contains("cb_data"), "callback 按钮丢了");
    }
}
