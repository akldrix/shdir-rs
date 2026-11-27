use crate::colors::{GREEN, RESET, UNDERLINE};
use clap::Parser;
use qrcode::{Color, QrCode};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(about = "Shdir file manager")]
pub struct Args {
    #[arg(short = 'c', long)]
    pub code: Option<String>,

    #[arg(short = 'a', long)]
    pub auth: bool,

    #[arg(long)]
    pub https: bool,

    #[arg(short = 'd', long)]
    pub dir: Option<PathBuf>,

    #[arg(short = 'u', long)]
    pub no_upload: bool,

    #[arg(short = 'p', long, default_value_t = 8000)]
    pub port: u16,
}

pub fn make_qr(args: &Args, local_ip: &str) {
    let protocol = if args.https { "https" } else { "http" };
    let url = format!("{}://{}:{}", protocol, local_ip, args.port);

    println!("\n{UNDERLINE}{GREEN} Copy Link: {url}/ {RESET}\n\n");

    let qr = QrCode::new(url.as_bytes()).unwrap();
    let black_block = "  ";
    let white_block = "\x1b[7m  \x1b[0m";
    let indent = "  ";

    let width = qr.width();
    let colors = qr.to_colors();

    for row in colors.chunks(width) {
        let line: String = row
            .iter()
            .map(|&c| {
                if c == Color::Dark {
                    black_block
                } else {
                    white_block
                }
            })
            .collect();
        println!("{}{}", indent, line);
    }
}
