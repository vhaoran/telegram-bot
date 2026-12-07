use std::ops::Not;

use crate::requests::*;
use crate::types::*;

/// Use this method to send a rich formatted message.
///
/// 注意：Bot API 10.5 新增 `sendRichMessage`。这里的 `rich_message` 先用 [RawJson] 原样承载
/// （对应官方 `InputRichMessage` 的 `markdown` / `html` / `blocks` 三选一），
/// 暂不建模 RichBlock / RichText 那一大坨联合体，占位但可直接使用。
#[derive(Debug, Clone, PartialEq, PartialOrd, Serialize)]
#[must_use = "requests do nothing unless sent"]
pub struct SendRichMessage {
    chat_id: ChatRef,
    /// 富文本内容，形如 `{"markdown":"# 标题"}` 或 `{"html":"<b>x</b>"}` 或 `{"blocks":[...]}`。
    rich_message: RawJson,

    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<Integer>,

    #[serde(skip_serializing_if = "Not::not")]
    disable_notification: bool,

    #[serde(skip_serializing_if = "Not::not")]
    protect_content: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,

    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

impl Request for SendRichMessage {
    type Type = JsonRequestType<Self>;
    type Response = JsonIdResponse<MessageOrChannelPost>;

    fn serialize(&self) -> Result<HttpRequest, Error> {
        Self::Type::serialize(RequestUrl::method("sendRichMessage"), self)
    }
}

impl SendRichMessage {
    pub fn new<C, R>(chat: C, rich_message: R) -> Self
    where
        C: ToChatRef,
        R: Into<RawJson>,
    {
        SendRichMessage {
            chat_id: chat.to_chat_ref(),
            rich_message: rich_message.into(),
            message_thread_id: None,
            disable_notification: false,
            protect_content: false,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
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

    pub fn message_effect_id(&mut self, id: impl Into<String>) -> &mut Self {
        self.message_effect_id = Some(id.into());
        self
    }

    pub fn reply_parameters(&mut self, params: ReplyParameters) -> &mut Self {
        self.reply_parameters = Some(params);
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

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn serialize_send_rich_message() {
        // markdown 形态：body 里应带 chat_id 与 rich_message.markdown
        let req = SendRichMessage::new(
            ChatId::new(1),
            serde_json::json!({"markdown": "# 标题\n正文"}),
        );
        let body = serde_json::to_string(&req).expect("序列化失败");
        println!("{}", body);
        assert!(body.contains(r#""rich_message":{"markdown""#), "rich_message 没进 body");
        assert!(body.contains(r#""chat_id":1"#), "chat_id 没进 body");
        assert!(!body.contains("disable_notification"), "默认参数不应出现");
    }

    #[test]
    fn serialize_send_rich_message_blocks() {
        // blocks 形态 + 可选参数
        let req = SendRichMessage::new(
            ChatId::new(-100),
            serde_json::json!({"blocks": [{"type": "paragraph", "text": "hi"}]}),
        );
        let body = serde_json::to_string(&req).expect("序列化失败");
        println!("{}", body);
        assert!(body.contains(r#""blocks""#), "blocks 没进 body");
    }

    #[test]
    fn request_uses_send_rich_message_method() {
        let req = SendRichMessage::new(ChatId::new(1), serde_json::json!({"markdown": "x"}));
        let http = req.serialize().expect("请求序列化失败");
        println!("{:#?}", http);
        assert!(format!("{:?}", http).contains("sendRichMessage"), "方法名不对");
    }
}
