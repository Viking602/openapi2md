use std::io;
use std::path::PathBuf;

use clap::Parser;

use openapi2md::parse_openapi;
use openapi2md::renderer::generate_markdown;

#[derive(Parser)]
#[command(about = "Convert OpenAPI specs to Markdown", version)]
struct Cli {
    #[arg(short, long, default_value = "./openapi.yaml", help = "Path to the OpenAPI input file")]
    input: PathBuf,

    #[arg(short, long, default_value = "./openapi.md", help = "Path to the Markdown output file")]
    output: PathBuf,

    #[arg(long, help = "Include Table of Contents")]
    toc: bool,

    #[arg(long, help = "Include Schemas section")]
    schemas: bool,
}

fn main() {
    let cli = Cli::parse();

    match parse_openapi(&cli.input) {
        Ok(spec) => {
            let markdown = generate_markdown(&spec, cli.toc, cli.schemas);

            match std::fs::write(&cli.output, markdown) {
                Ok(()) => println!("Generated: {}", cli.output.display()),
                Err(e) => {
                    eprintln!("IO error writing output: {}", e);
                    std::process::exit(2);
                }
            }
        }
        Err(e) => {
            let exit_code = if e.is::<io::Error>() {
                eprintln!("IO error: {}", e);
                2
            } else {
                eprintln!("Parse error: {}", e);
                1
            };
            std::process::exit(exit_code);
        }
    }
}
