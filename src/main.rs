use std::env;
use std::process::ExitCode;

use fmode::parse_mode;

fn run(args: Vec<String>) -> Result<u8, String> {
    let mut input: Option<String> = None;
    let mut check = false;
    let mut json = false;

    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            "--json" => json = true,
            "-h" | "--help" => {
                println!("Usage: fmode <mode> [--check] [--json]");
                println!("  <mode>   octal permission bits");
                println!("  --check  exit 0 if normalized, 1 if masked");
                println!("  --json   print a compact JSON report");
                return Ok(0);
            }
            value if value.starts_with('-') => return Err(format!("unknown flag: {value}")),
            value => {
                if input.is_some() {
                    return Err("expected exactly one mode".to_string());
                }
                input = Some(value.to_string());
            }
        }
    }

    let input = input.ok_or_else(|| "missing mode argument".to_string())?;
    let parsed = parse_mode(&input).map_err(|err| err.to_string())?;

    if json {
        println!("{}", parsed.report_json(&input));
    } else if check {
        if parsed.is_normalized() {
            println!("{} normalized", parsed.mode().octal());
        } else {
            println!("{} -> {}", input, parsed.mode().octal());
        }
    } else {
        print!("octal {}  symbolic {}", parsed.mode().octal(), parsed.mode().symbolic());
        let labels = parsed.mode().special_labels();
        if !labels.is_empty() {
            print!("  special {}", labels.join(","));
        }
        println!();
    }

    if check && !parsed.is_normalized() {
        Ok(1)
    } else {
        Ok(0)
    }
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}
