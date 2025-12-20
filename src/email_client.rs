//! src/email_client.rs
use crate::domain::SubscriberEmail;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone)]
pub struct EmailClient {
    pub sender: SubscriberEmail,
    pub url: String,
    pub token: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct EmailResponse {
    error_code: u8,
    message: String,
    pub message_ID: Uuid,
    submitted_at: DateTime<Utc>,
    to: SubscriberEmail,
}

impl EmailClient {
    pub async fn send_email(
        &self,
        recipient: SubscriberEmail,
        subject: String,
        html_content: String,
        text_content: String,
        token: String,
    ) -> Result<EmailResponse> {
        let client = Client::new();

        let payload = SendEmailRequest {
            from: self.sender.email.clone(),
            to: recipient.email.clone(),
            subject,
            html_body: html_content,
            text_body: text_content,
        };
        println!("{:?}", &payload);
        let response = client
            .post(&self.url)
            .header("X-Postmark-Server-Token", token)
            .json(&payload)
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            anyhow::bail!("Email API error {status}: {body}");
        }

        let parsed = serde_json::from_str::<EmailResponse>(&body)?;
        Ok(parsed)
    }
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "PascalCase")]
struct SendEmailRequest {
    from: String,
    to: String,
    subject: String,
    html_body: String,
    text_body: String,
}
