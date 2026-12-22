use base64::{
    alphabet,
    engine::{self, general_purpose},
    Engine as _,
};

/// Input used to build an RFC 2822 email message.
pub struct MessageInput {
    pub from: String,
    pub to: String,
    pub subject: String,
    pub body: String,
    pub attachments: Vec<EmailAttachment>,
}

/// An attachment to add to an email built from a [`MessageInput`].
#[derive(Debug, Clone, PartialEq)]
pub struct EmailAttachment {
    pub filename: String,
    pub content_type: String,
    pub data: Vec<u8>,
}

impl EmailAttachment {
    pub fn new(
        filename: impl Into<String>,
        content_type: impl Into<String>,
        data: Vec<u8>,
    ) -> Self {
        Self {
            filename: filename.into(),
            content_type: content_type.into(),
            data,
        }
    }
}

fn build_email_message(input: MessageInput) -> String {
    let boundary = format!(
        "----=_Boundary_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );

    let mut msg = String::new();
    msg.push_str(&format!("From: {}\r\n", input.from));
    msg.push_str(&format!("To: {}\r\n", input.to));
    msg.push_str(&format!("Subject: {}\r\n", input.subject));
    msg.push_str("MIME-Version: 1.0\r\n");

    if input.attachments.is_empty() {
        msg.push_str("Content-Type: text/plain; charset=\"UTF-8\"\r\n\r\n");
        msg.push_str(input.body.as_str());
        return msg;
    }

    msg.push_str(&format!(
        "Content-Type: multipart/mixed; boundary=\"{}\"\r\n\r\n",
        boundary
    ));
    msg.push_str(&format!("--{}\r\n", boundary));
    msg.push_str("Content-Type: text/plain; charset=\"UTF-8\"\r\n\r\n");
    msg.push_str(input.body.as_str());
    msg.push_str("\r\n");

    for attachment in input.attachments {
        let encoded_data = base64::engine::general_purpose::STANDARD.encode(&attachment.data);
        msg.push_str(&format!("--{}\r\n", boundary));
        msg.push_str(&format!(
            "Content-Type: {}; name=\"{}\"\r\n",
            attachment.content_type, attachment.filename
        ));
        msg.push_str(&format!(
            "Content-Disposition: attachment; filename=\"{}\"\r\n",
            attachment.filename
        ));
        msg.push_str("Content-Transfer-Encoding: base64\r\n\r\n");
        for chunk in encoded_data.as_bytes().chunks(76) {
            msg.push_str(&format!("{}\r\n", std::str::from_utf8(chunk).unwrap()));
        }
    }
    msg.push_str(&format!("--{}--\r\n", boundary));
    msg
}

/// Builds an RFC 2822 message from the input and encodes it as base64url, ready to be used as
/// the `raw` field of a message.
pub fn build_encoded_email_message(input: MessageInput) -> String {
    let message = build_email_message(input);
    encode_string_to_base64url(&message)
}

fn encode_string_to_base64url(input: &str) -> String {
    const CUSTOM_ENGINE: engine::GeneralPurpose =
        engine::GeneralPurpose::new(&alphabet::URL_SAFE, general_purpose::NO_PAD);
    CUSTOM_ENGINE.encode(input)
}
