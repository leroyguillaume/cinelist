use std::{io::IsTerminal, net::SocketAddr, sync::Arc};

use anyhow::Context;
use chrono::Duration;
use cinelist_api::{AppState, JwtKeys, MIGRATOR, Settings, bootstrap_admin, router};
use clap::{Parser, ValueEnum};
use sqlx::postgres::PgPoolOptions;
use tracing::info;
use tracing_subscriber::EnvFilter;

const MIN_JWT_SECRET_LENGTH: usize = 32;

#[derive(Clone, Copy, ValueEnum)]
enum LogFormat {
    Text,
    Json,
}

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Address the HTTP server listens on.
    #[arg(long, env = "BIND_ADDR", default_value_t = SocketAddr::from(([0, 0, 0, 0], 8080)))]
    bind_addr: SocketAddr,

    /// Postgres connection string.
    #[arg(long, env = "DATABASE_URL", hide_env_values = true)]
    database_url: String,

    /// Largest number of pooled database connections.
    #[arg(long, env = "DATABASE_MAX_CONNECTIONS", default_value_t = 10)]
    database_max_connections: u32,

    /// Username of the administrator, created or updated at startup.
    #[arg(long, env = "ADMIN_USERNAME", default_value = "admin")]
    admin_username: String,

    /// Password of the administrator, reset at every startup.
    #[arg(long, env = "ADMIN_PASSWORD", hide_env_values = true)]
    admin_password: String,

    /// Secret signing the JWTs (HS256), at least 32 bytes. Changing it signs everyone out.
    #[arg(long, env = "JWT_SECRET", hide_env_values = true)]
    jwt_secret: String,

    /// Days an issued JWT stays valid.
    #[arg(long, env = "TOKEN_TTL_DAYS", default_value_t = 30)]
    token_ttl_days: i64,

    /// Days an invitation link stays valid.
    #[arg(long, env = "INVITATION_TTL_DAYS", default_value_t = 7)]
    invitation_ttl_days: i64,

    /// Drop the `Secure` attribute of the session cookie, to serve plain HTTP.
    #[arg(long, env = "COOKIE_INSECURE")]
    cookie_insecure: bool,

    /// `tracing` filter directive (e.g. `info`, `cinelist_api=debug,tower_http=debug`).
    ///
    /// Syntax: <https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html#directives>
    #[arg(long, env = "LOG_FILTER", default_value = "info")]
    log_filter: String,

    /// Format of the logs, written to stderr.
    #[arg(long, env = "LOG_FORMAT", value_enum, default_value_t = LogFormat::Text)]
    log_format: LogFormat,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    // `EnvFilter::new` would silently drop a directive it cannot parse.
    let filter = EnvFilter::try_new(&cli.log_filter).context("parsing LOG_FILTER")?;
    let logs = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal());
    match cli.log_format {
        LogFormat::Text => logs.init(),
        LogFormat::Json => logs.json().init(),
    }

    // HS256 is only as strong as its key; RFC 7518 §3.2 wants at least 256 bits.
    anyhow::ensure!(
        cli.jwt_secret.len() >= MIN_JWT_SECRET_LENGTH,
        "JWT_SECRET must be at least {MIN_JWT_SECRET_LENGTH} bytes long"
    );

    let pool = PgPoolOptions::new()
        .max_connections(cli.database_max_connections)
        .connect(&cli.database_url)
        .await
        .context("connecting to the database")?;
    MIGRATOR
        .run(&pool)
        .await
        .context("running database migrations")?;
    info!("database migrated");
    bootstrap_admin(&pool, &cli.admin_username, cli.admin_password).await?;

    let state = AppState {
        pool: pool.clone(),
        settings: Arc::new(Settings {
            token_ttl: Duration::days(cli.token_ttl_days),
            invitation_ttl: Duration::days(cli.invitation_ttl_days),
            cookie_insecure: cli.cookie_insecure,
            jwt: JwtKeys::from_secret(cli.jwt_secret.as_bytes()),
        }),
    };
    let listener = tokio::net::TcpListener::bind(cli.bind_addr)
        .await
        .with_context(|| format!("binding {}", cli.bind_addr))?;
    info!(addr = %cli.bind_addr, "listening");
    axum::serve(listener, router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("serving HTTP")?;
    pool.close().await;
    info!("stopped");
    Ok(())
}

async fn shutdown_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut interrupt = signal(SignalKind::interrupt()).expect("SIGINT handler");
    let mut terminate = signal(SignalKind::terminate()).expect("SIGTERM handler");
    tokio::select! {
        _ = interrupt.recv() => info!("SIGINT received, draining"),
        _ = terminate.recv() => info!("SIGTERM received, draining"),
    }
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, builder::Resettable};

    use super::*;

    #[test]
    fn logs_text_by_default() {
        let command = Cli::command();

        let format = command
            .get_arguments()
            .find(|argument| argument.get_id() == "log_format")
            .expect("--log-format");

        assert_eq!(format.get_default_values(), ["text"]);
    }

    #[test]
    fn keeps_cookies_secure_by_default() {
        // `.cargo/config.toml` sets `COOKIE_INSECURE` for `cargo test`.
        let command = Cli::command().mut_args(|argument| argument.env(Resettable::Reset));

        let matches = command
            .try_get_matches_from([
                "cinelist-api",
                "--database-url=postgres://localhost",
                "--admin-password=password",
                "--jwt-secret=secret",
            ])
            .expect("arguments");

        assert!(!matches.get_flag("cookie_insecure"));
    }
}
