use std::env;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use jmin::minify_into;

fn main() {
    if let Err(message) = run() {
        eprintln!("jmin: {message}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "-o" | "--out" => {
                let value = args.next().ok_or_else(|| "missing value after --out".to_string())?;
                output = Some(value);
            }
            "-" => set_input(&mut input, "-")?,
            flag if flag.starts_with('-') => return Err(format!("unknown option: {flag}")),
            path => set_input(&mut input, path)?,
        }
    }
    let input = input.ok_or_else(|| "missing input path (use - for stdin)".to_string())?;
    if output.as_deref() == Some(input.as_str()) && input != "-" {
        return Err("refusing to overwrite input; choose a different --out path".to_string());
    }
    let reader: Box<dyn Read> = if input == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(BufReader::new(File::open(&input).map_err(|err| format!("open {input}: {err}"))?))
    };
    let writer: Box<dyn Write> = match output.as_deref() {
        Some("-") | None => Box::new(io::stdout()),
        Some(path) => {
            let file = File::create(path).map_err(|err| format!("create {path}: {err}"))?;
            Box::new(BufWriter::new(file))
        }
    };
    minify_into(reader, writer).map_err(|err| err.to_string())
}

fn set_input(slot: &mut Option<String>, value: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err("input specified more than once".to_string());
    }
    *slot = Some(value.to_string());
    Ok(())
}

fn print_help() {
    println!("jmin - minify JSON without reordering keys\n\nUsage:\n  jmin <input.json> [--out <output.json>]\n  jmin - --out -\n\nOptions:\n  -o, --out <path>  output path (default: stdout)\n  -h, --help        show this help\n\nUse - for stdin or stdout.");
}
