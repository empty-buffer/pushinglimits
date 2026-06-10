use std::path::PathBuf;

use clap::Parser;
use pushtolimits::curl::{import_dir, LoadTestDefaults};

/// Import curl files from configs/import/ into configs/.
#[derive(Debug, Parser)]
#[command(name = "curl2config")]
struct Args {
    /// Directory with curl files to import.
    #[arg(long, default_value = "./configs/import")]
    import_dir: PathBuf,

    /// Directory for generated JSON configs.
    #[arg(long, default_value = "./configs")]
    config_dir: PathBuf,

    #[arg(long, default_value_t = 1)]
    concurrent_requests: u32,

    #[arg(long, default_value_t = 1)]
    duration_seconds: u32,

    #[arg(long, default_value_t = 1)]
    request_per_second: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let defaults = LoadTestDefaults {
        concurrent_requests: args.concurrent_requests,
        duration_seconds: args.duration_seconds,
        request_per_second: args.request_per_second,
    };

    match import_dir(&args.import_dir, &args.config_dir, defaults) {
        Ok(results) if results.is_empty() => {
            println!(
                "No files to import in {}",
                args.import_dir.display()
            );
        }
        Ok(results) => {
            for result in results {
                println!(
                    "Imported {} -> {}",
                    result.source.display(),
                    result.output.display()
                );
            }
        }
        Err(errors) => {
            for err in &errors {
                eprintln!("Error: {err}");
            }
            std::process::exit(1);
        }
    }

    Ok(())
}
