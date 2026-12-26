use std::{env, net::SocketAddr};

use anyhow::{bail, Context, Result};

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub encryption_key: String,
    pub bootstrap_token: String,
    pub app_origin: String,
    pub cookie_secure: bool,
    pub bind_addr: SocketAddr,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let database_url = required("DATABASE_URL")?;
        let encryption_key = required("ENCRYPTION_KEY")?;
        let bootstrap_token = required("BOOTSTRAP_TOKEN")?;
        if bootstrap_token.len() < 32 {
            bail!("BOOTSTRAP_TOKEN must contain at least 32 characters");
        }
        let origin_value = env::var("APP_ORIGIN").unwrap_or_else(|_| "http://localhost:8080".into());
        let parsed = url::Url::parse(&origin_value).context("invalid APP_ORIGIN")?;
        if !matches!(parsed.scheme(), "https" | "http") || parsed.host_str().is_none()
            || parsed.path() != "/" || parsed.query().is_some() || parsed.fragment().is_some()
        {
            bail!("APP_ORIGIN must be only a http(s) scheme and host, with optional port");
        }
        let app_origin = parsed.origin().ascii_serialization();
        let cookie_secure = env::var("COOKIE_SECURE").unwrap_or_else(|_| "false".into()) == "true";
        if app_origin.starts_with("https://") && !cookie_secure {
            bail!("COOKIE_SECURE must be true for an HTTPS APP_ORIGIN");
        }
        let bind_addr = env::var("BIND_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:3001".into())
            .parse()
            .context("invalid BIND_ADDR")?;
        Ok(Self { database_url, encryption_key, bootstrap_token, app_origin, cookie_secure, bind_addr })
    }
}

fn required(name: &str) -> Result<String> {
    let value = env::var(name).with_context(|| format!("{name} must be set"))?;
    if value.trim().is_empty() {
        bail!("{name} must not be empty");
    }
    Ok(value)
}
