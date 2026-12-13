mod engine;
mod tui;

use anyhow::Result;
use clap::Parser;
use mangofetch_cli_common::{
    build_theme, dispatch_command,
    reporter::{CLIReporter, CliTheme},
    AppMeta, Commands,
};
use mangofetch_core::core::manager::queue::DownloadQueue;
use mangofetch_core::core::manager::recovery;
use mangofetch_core::core::registry::PlatformRegistry;
use mangofetch_core::core::traits::DownloadReporter;
use std::sync::Arc;

const APP_META: AppMeta = AppMeta {
    version: env!("CARGO_PKG_VERSION"),
    author: "TropicalDev",
    repository: "https://github.com/julesklord/mangofetch",
};

#[derive(Parser)]
#[command(name = "mangofetch")]
#[command(about = "MangoFetch Command Line Interface", long_about = None)]
#[command(version = env!("CARGO_PKG_VERSION"))]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Theme: 'brutalist' (default), 'zen', or 'auto'
    #[arg(long, default_value = "auto")]
    theme: String,

    /// Force ASCII-only output (no Unicode)
    #[arg(long)]
    ascii_only: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let is_tui = cli.command.is_none();

    mangofetch_core::core::logger::init_logging_ext(cli.verbose, !is_tui);
    recovery::init_from_disk();

    let theme: Arc<dyn CliTheme> = build_theme(&cli.theme, cli.ascii_only);

    // Avoid writing CLI progress bars to stdout while the ratatui TUI owns the terminal.
    let reporter: Option<Arc<dyn DownloadReporter>> = if is_tui {
        None
    } else {
        Some(Arc::new(CLIReporter::with_theme(theme.clone())))
    };

    let registry = Arc::new(PlatformRegistry::with_default_platforms());

    let mut q_obj = DownloadQueue::new(3, reporter.clone());
    q_obj.load_from_recovery(&registry);
    let queue = Arc::new(tokio::sync::Mutex::new(q_obj));

    if let Some(command) = cli.command {
        dispatch_command(command, &registry, &queue, reporter, &theme, &APP_META).await?;
    } else {
        tui::run(queue.clone(), registry.clone()).await?;
    }

    Ok(())
}
