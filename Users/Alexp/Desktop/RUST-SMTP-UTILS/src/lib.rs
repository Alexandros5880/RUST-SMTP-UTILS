use lettre::message::{Mailbox, Message as LettreMessage};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{SmtpTransport, Transport};
use std::thread::sleep;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub timeout_secs: u64,
    pub retries: u8,
    pub retry_delay_ms: u64,
}

impl SmtpConfig {
    pub fn from_env() -> Result<Self, std::env::VarError> {
        let host = std::env::var("SMTP_HOST").unwrap_or_else(|_| "smtp.gmail.com".into());
        let port = std::env::var("SMTP_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(587);
        let username = std::env::var("SMTP_USERNAME")?;
        let password = std::env::var("SMTP_PASSWORD")?;

        Ok(Self {
            host,
            port,
            username,
            password,
            timeout_secs: 10,
            retries: 2,
            retry_delay_ms: 500,
        })
    }
}

pub fn send_text_email(
    config: &SmtpConfig,
    from: Mailbox,
    to: Mailbox,
    subject: String,
    body: String,
    reply_to: Option<Mailbox>,
) -> Result<(), lettre::transport::smtp::Error> {
    let mut builder = LettreMessage::builder().from(from).to(to).subject(subject);
    if let Some(rt) = reply_to {
        builder = builder.reply_to(rt);
    }
    let email = builder.body(body).unwrap();

    let creds = Credentials::new(config.username.clone(), config.password.clone());
    let mailer = SmtpTransport::starttls_relay(&config.host)
        .unwrap()
        .port(config.port)
        .credentials(creds)
        .timeout(Some(Duration::from_secs(config.timeout_secs)))
        .build();

    let mut last_err: Option<lettre::transport::smtp::Error> = None;
    for attempt in 1..=config.retries {
        match mailer.send(&email) {
            Ok(_) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt < config.retries {
                    sleep(Duration::from_millis(config.retry_delay_ms));
                }
            }
        }
    }

    Err(last_err.expect("SMTP send failed without error"))
}
