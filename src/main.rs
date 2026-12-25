use just_damn::{smash_screen_with, trigger_damn, DamnMode, DamnVariant, OverlayConfig};
use std::env;
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    let mut config = OverlayConfig::default();
    let mut mode = "screen";
    let mut count = 1usize;
    let mut explicit_variant = false;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("just-damn {}\nUsage: just-damn [--text|--popup] [OPTIONS]\nDefault: native full-screen storm for 10 seconds\n--duration SECS --interval MS --min-size PX --max-size PX --max-hits N\n--opaque --block-clicks --no-esc --classic --long-n --multi --random --loud --lower --count N", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("just-damn {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "-t" | "--text" => mode = "text",
            "--popup" | "-v" | "--visual" => mode = "popup",
            "-l" | "--loud" => config.loud = Some(true),
            "--lower" => config.loud = Some(false),
            "--classic" => {
                config.variant = DamnVariant::Classic;
                explicit_variant = true;
            }
            "--long-n" => {
                config.variant = DamnVariant::LongN;
                explicit_variant = true;
            }
            "--multi" => {
                config.variant = DamnVariant::StretchLetters;
                explicit_variant = true;
            }
            "--random" => {
                config.variant = DamnVariant::Random;
                explicit_variant = true;
            }
            "--opaque" => config.opaque = true,
            "--block-clicks" => config.click_through = false,
            "--no-esc" => config.esc_to_exit = false,
            "--duration" | "-d" => {
                let value = args.next().and_then(|v| v.parse::<f64>().ok());
                match value {
                    Some(v) if (0.0..=86400.0).contains(&v) => match Duration::try_from_secs_f64(v)
                    {
                        Ok(duration) => config.duration = duration,
                        Err(_) => return error("invalid --duration"),
                    },
                    _ => return error("invalid --duration"),
                }
            }
            "--interval" | "-i" => match args.next().and_then(|v| v.parse::<u64>().ok()) {
                Some(v) if v >= 20 => config.interval = Duration::from_millis(v),
                _ => return error("invalid --interval"),
            },
            "--min-size" => match args.next().and_then(|v| v.parse::<u32>().ok()) {
                Some(v) if v >= 12 => config.min_font_size = v,
                _ => return error("invalid --min-size"),
            },
            "--max-size" => match args.next().and_then(|v| v.parse::<u32>().ok()) {
                Some(v) if v >= 12 => config.max_font_size = v,
                _ => return error("invalid --max-size"),
            },
            "--max-hits" => match args.next().and_then(|v| v.parse::<usize>().ok()) {
                Some(v) if v > 0 => config.max_hits = v,
                _ => return error("invalid --max-hits"),
            },
            "--count" | "-c" => match args.next().and_then(|v| v.parse::<usize>().ok()) {
                Some(v) if v > 0 => count = v,
                _ => return error("invalid --count"),
            },
            _ => return error(&format!("unknown option: {arg}")),
        }
    }
    if config.min_font_size > config.max_font_size {
        return error("--min-size cannot exceed --max-size");
    }
    let result = if mode == "screen" {
        smash_screen_with(&config)
    } else {
        let variant = if explicit_variant {
            config.variant
        } else {
            DamnVariant::Classic
        };
        let loud = config.loud.unwrap_or(false);
        let output_mode = if mode == "text" {
            DamnMode::Text
        } else {
            DamnMode::Visual
        };
        (0..count).try_for_each(|_| trigger_damn(output_mode, variant, loud).map(|_| ()))
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => error(&e.to_string()),
    }
}
fn error(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::FAILURE
}
