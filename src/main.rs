use clap::Parser;


/// Rust echo
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input text
    #[arg(required = true)]
    text: Vec<String>,

    /// Do not print newline
    #[arg(short = 'n')]
    omit_newline: bool,
}


fn main() {
    let matches = Args::parse();

    let ending = if matches.omit_newline { "" } else { "\n" };
    print!("{}{}", matches.text.join(" "), ending);
}
