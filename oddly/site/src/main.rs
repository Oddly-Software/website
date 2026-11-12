//! `oddly-website`: the command line for the Oddly Software website.
//!
//! ```text
//! oddly-website serve [--config PATH]          run the site
//! oddly-website check [--config PATH]          check the configuration and content, then exit
//! oddly-website --version | --help
//! ```
//!
//! Without `--config`, the path comes from `ODDLY_CONFIG`; without either, defaults apply
//! (listen on 127.0.0.1:8080). Log detail follows `RUST_LOG`, `info` by default.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use oddly_site::{Config, Content, Site, app};
use tracing_subscriber::EnvFilter;

const USAGE: &str =
    "usage: oddly-website <serve|check> [--config PATH]\n       oddly-website --version";

enum Command {
    Serve(Option<PathBuf>),
    Check(Option<PathBuf>),
    Version,
    Help,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let command = args.next().ok_or("no command given")?;
    let mut config = std::env::var_os("ODDLY_CONFIG").map(PathBuf::from);
    match command.as_str() {
        "--version" | "-V" => return Ok(Command::Version),
        "--help" | "-h" | "help" => return Ok(Command::Help),
        "serve" | "check" => {}
        other => return Err(format!("unknown command {other:?}")),
    }
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => config = Some(args.next().ok_or("--config needs a path")?.into()),
            other => return Err(format!("unknown option {other:?}")),
        }
    }
    Ok(if command == "serve" {
        Command::Serve(config)
    } else {
        Command::Check(config)
    })
}

fn load_config(path: Option<PathBuf>) -> Result<Config, String> {
    match path {
        Some(path) => Config::load(&path).map_err(|e| e.to_string()),
        None => Ok(Config::default()),
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::warn!(%error, "cannot listen for Ctrl+C");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
    tracing::info!("shutting down");
}

async fn serve(config: Config) -> Result<(), String> {
    let site = Site::open(config).await.map_err(|e| e.to_string())?;
    let listen = site.config.listen;
    let listener = tokio::net::TcpListener::bind(listen)
        .await
        .map_err(|e| format!("cannot listen on {listen}: {e}"))?;
    tracing::info!(
        %listen,
        url = %site.config.site_url,
        pages = site.nup.all().count(),
        posts = site.posts.len(),
        "serving"
    );
    let app =
        app::router(Arc::new(site)).into_make_service_with_connect_info::<std::net::SocketAddr>();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| format!("server stopped: {e}"))
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let command = match parse_args(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let result = match command {
        Command::Version => {
            println!("oddly-website {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::Help => {
            println!("{USAGE}");
            Ok(())
        }
        Command::Check(path) => load_config(path).and_then(|config| {
            let content = Content::load(&config).map_err(|e| e.to_string())?;
            let drafts = content.posts.iter().filter(|p| p.draft).count();
            println!(
                "configuration and content are valid ({} Nup pages, {} dev log posts, {drafts} shown as drafts)",
                content.nup.all().count(),
                content.posts.len(),
            );
            Ok(())
        }),
        Command::Serve(path) => load_config(path).and_then(|config| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .map_err(|e| format!("cannot start the runtime: {e}"))?
                .block_on(serve(config))
        }),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
