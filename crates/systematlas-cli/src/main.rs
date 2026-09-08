use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use systematlas_core::{
    Atlas, ExportRequestV1, HistoryRange, ReportFormat, APP_NAME, APP_TAGLINE, SCHEMA_VERSION,
};

#[derive(Parser)]
#[command(
    name = "systematlas",
    version,
    about = "Know your machine. Local-first system intelligence."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print version and schema
    Version,
    /// Collect a full snapshot and print JSON
    Snapshot,
    /// Run the offline diagnostic engine
    Diagnostics,
    /// Print the explainable health score
    Health,
    /// Export a report
    Export {
        #[arg(long, value_enum, default_value_t = FormatArg::Markdown)]
        format: FormatArg,
        #[arg(long, default_value_t = true)]
        redact: bool,
    },
    /// Query local history
    History {
        #[arg(long, value_enum, default_value_t = RangeArg::Hours24)]
        range: RangeArg,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum FormatArg {
    Json,
    Markdown,
    Csv,
}

#[derive(Clone, Copy, ValueEnum)]
enum RangeArg {
    Hours24,
    Days7,
    Days30,
    Days90,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();
    match cli.command {
        Commands::Version => {
            println!("{APP_NAME} {}", env!("CARGO_PKG_VERSION"));
            println!("{APP_TAGLINE}");
            println!("schemaVersion={SCHEMA_VERSION}");
        }
        Commands::Snapshot => {
            let atlas = Atlas::open_default()?;
            let snap = atlas.tick_normal()?;
            println!("{}", serde_json::to_string_pretty(&snap)?);
        }
        Commands::Diagnostics => {
            let atlas = Atlas::open_default()?;
            let _ = atlas.tick_normal()?;
            let report = atlas.diagnostics()?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Commands::Health => {
            let atlas = Atlas::open_default()?;
            let _ = atlas.tick_normal()?;
            let health = atlas.health()?;
            println!("{}", serde_json::to_string_pretty(&health)?);
        }
        Commands::Export { format, redact } => {
            let atlas = Atlas::open_default()?;
            let _ = atlas.tick_normal()?;
            let result = atlas.export(ExportRequestV1 {
                format: match format {
                    FormatArg::Json => ReportFormat::Json,
                    FormatArg::Markdown => ReportFormat::Markdown,
                    FormatArg::Csv => ReportFormat::Csv,
                },
                redact,
            })?;
            println!("{}", result.content);
        }
        Commands::History { range } => {
            let atlas = Atlas::open_default()?;
            let points = atlas.history(match range {
                RangeArg::Hours24 => HistoryRange::Hours24,
                RangeArg::Days7 => HistoryRange::Days7,
                RangeArg::Days30 => HistoryRange::Days30,
                RangeArg::Days90 => HistoryRange::Days90,
            })?;
            println!("{}", serde_json::to_string_pretty(&points)?);
        }
    }
    Ok(())
}
