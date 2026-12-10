use sema_v0::{Composable, Markdown, Printable};
use std::{
    env, fs,
    io::{self, Read},
    process,
};
fn main() {
    let mut args = env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "print".into());
    if mode != "print" && mode != "tree" {
        eprintln!("usage: sema-v0 [print|tree] [path]; defaults to stdin");
        process::exit(2);
    }
    let source = if let Some(path) = args.next() {
        fs::read_to_string(path)
    } else {
        let mut s = String::new();
        io::stdin().read_to_string(&mut s).map(|_| s)
    };
    let result = source
        .map_err(|e| e.to_string())
        .and_then(|s| Markdown(s).compose().map_err(|e| e.to_string()))
        .and_then(|d| {
            if mode == "tree" {
                Ok(format!("{d:#?}\n"))
            } else {
                d.print().map(|m| m.0).map_err(|e| e.to_string())
            }
        });
    match result {
        Ok(s) => print!("{s}"),
        Err(e) => {
            eprintln!("{e}");
            process::exit(1);
        }
    }
}
