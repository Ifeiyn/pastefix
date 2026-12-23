use std::io::{self, BufRead, BufReader, IsTerminal, Read, Write};
use std::{env, fs, process};

const HELP: &str = "pastefix - fix text copied from PDFs

USAGE:
  pastefix [OPTIONS] [FILE]     (reads stdin if no FILE)

OPTIONS:
  -i, --interactive   Review each change: y = accept, n = keep, q = stop
  -w, --write         Save to FILE (original kept as FILE.bak)
  -a, --ascii         Also replace curly quotes, long dashes, ligatures
  -h, --help          Show this help";

fn main() {
    if let Err(e) = run() {
        eprintln!("pastefix: {e}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let (mut interactive, mut write, mut ascii) = (false, false, false);
    let mut path: Option<String> = None;

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "-i" | "--interactive" => interactive = true,
            "-w" | "--write" => write = true,
            "-a" | "--ascii" => ascii = true,
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            s if s.starts_with('-') => return Err(format!("unknown option {s} (try --help)")),
            _ if path.is_some() => return Err("only one FILE at a time".into()),
            _ => path = Some(arg),
        }
    }
    if write && path.is_none() {
        return Err("--write needs a FILE".into());
    }

    let text = match &path {
        Some(p) => fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?,
        None => {
            if io::stdin().is_terminal() {
                return Err("give a FILE or pipe text in (try --help)".into());
            }
            let mut s = String::new();
            io::stdin().read_to_string(&mut s).map_err(|e| e.to_string())?;
            s
        }
    };

    // Answers come from the keyboard, even when the text was piped in.
    let mut keys: Option<Box<dyn BufRead>> = if !interactive {
        None
    } else if path.is_some() {
        Some(Box::new(BufReader::new(io::stdin())))
    } else {
        let tty = fs::File::open("/dev/tty").map_err(|e| format!("no terminal: {e}"))?;
        Some(Box::new(BufReader::new(tty)))
    };

    let mut result = Vec::new();
    let mut stopped = false;
    for lines in pastefix::paragraphs(&text) {
        let old = lines.join("\n");
        let mut new = pastefix::fix_paragraph(&lines);
        if ascii {
            new = pastefix::to_ascii_punctuation(&new);
        }
        let accept = match keys.as_mut() {
            _ if stopped => false,
            Some(k) if old != new => {
                eprintln!("\n--- before\n{old}\n+++ after\n{new}");
                eprint!("accept? [y/n/q] ");
                io::stderr().flush().ok();
                let mut answer = String::new();
                let read = k.read_line(&mut answer).map_err(|e| e.to_string())?;
                stopped = read == 0 || answer.trim() == "q";
                answer.trim() == "y"
            }
            _ => true,
        };
        result.push(if accept { new } else { old });
    }
    let mut output = result.join("\n\n");
    if !output.is_empty() {
        output.push('\n');
    }

    match path {
        Some(p) if write => {
            fs::copy(&p, format!("{p}.bak")).map_err(|e| format!("backup failed: {e}"))?;
            fs::write(&p, output).map_err(|e| format!("{p}: {e}"))?;
            eprintln!("saved {p} (original in {p}.bak)");
        }
        _ => io::stdout().write_all(output.as_bytes()).map_err(|e| e.to_string())?,
    }
    Ok(())
}
