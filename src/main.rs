use just_damn::{trigger_damn, DamnMode, DamnVariant};
use std::env;
use std::process::ExitCode;

fn print_help() {
    println!("just-damn {}", env!("CARGO_PKG_VERSION"));
    println!("USAGE: just-damn [OPTIONS]");
    println!("  -l, --loud          Uppercase output");
    println!("      --long-n        Stretch trailing n");
    println!("      --multi         Repeat d/a/m/n");
    println!("      --random        Random variant");
    println!("  -v, --visual        Native OS popup");
    println!("  -c, --count NUM     Repeat (default: 1)");
    println!("  -V, --version       Print version");
    println!("  -h, --help          Print help");
}

fn main() -> ExitCode {
    let mut mode = DamnMode::Text;
    let mut variant = DamnVariant::Classic;
    let mut loud = false;
    let mut count = 1usize;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("just-damn {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "-l" | "--loud" => loud = true,
            "--long-n" => variant = DamnVariant::LongN,
            "--multi" => variant = DamnVariant::StretchLetters,
            "--random" => variant = DamnVariant::Random,
            "-v" | "--visual" => mode = DamnMode::Visual,
            "-c" | "--count" => match args.next().and_then(|v| v.parse::<usize>().ok()) {
                Some(n) if n > 0 => count = n,
                _ => {
                    eprintln!("error: --count requires a positive integer");
                    return ExitCode::FAILURE;
                }
            },
            other => {
                eprintln!("error: unknown option '{other}' (try --help)");
                return ExitCode::FAILURE;
            }
        }
    }
    for _ in 0..count {
        if let Err(err) = trigger_damn(mode, variant, loud) {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
