//! Interface en ligne de commande.

use std::io::Write;
use std::path::Path;

use crate::css::{bundle, minify};

const HELP: &str = "\
Usage:
  aurora css <entry.css> -o <output.css> [--no-minify]
  aurora site <src> -o <out>
  aurora check <dir>
  aurora serve <dir> [--port <n>]
  aurora --help | --version

Commands:
  css     Bundle the @import tree of a stylesheet and minify it
  site    Build a static site from <src>/pages, <src>/layouts and <src>/partials
  check   Check the pages of a built site: links, anchors, third-party resources, basics
  serve   Serve a directory over HTTP on 127.0.0.1 (default port 3001)
";

const DEFAULT_PORT: u16 = 3001;
const EXIT_OK: u8 = 0;
const EXIT_FAILURE: u8 = 1;
const EXIT_USAGE: u8 = 2;

/// Exécute la commande décrite par `args` (sans le nom du programme).
/// Retourne le code de sortie : 0 succès, 1 erreur d'exécution, 2 erreur d'usage.
pub fn run(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> u8 {
    let outcome = match args.first().map(String::as_str) {
        Some("--help" | "-h") => write!(stdout, "{HELP}").map_err(Failure::from),
        Some("--version" | "-V") => {
            writeln!(stdout, "aurora {}", env!("CARGO_PKG_VERSION")).map_err(Failure::from)
        }
        Some("css") => css(&args[1..], stdout, stderr),
        Some("site") => site(&args[1..], stdout),
        Some("check") => check(&args[1..], stdout),
        Some("serve") => serve(&args[1..], stdout),
        _ => Err(Failure::Usage),
    };
    // Si l'écriture du diagnostic échoue à son tour, il n'y a plus rien à signaler.
    match outcome {
        Ok(()) => EXIT_OK,
        Err(Failure::Usage) => {
            let _ = write!(stderr, "{HELP}");
            EXIT_USAGE
        }
        Err(Failure::Runtime(message)) => {
            let _ = writeln!(stderr, "error: {message}");
            EXIT_FAILURE
        }
    }
}

enum Failure {
    Usage,
    Runtime(String),
}

impl From<std::io::Error> for Failure {
    fn from(error: std::io::Error) -> Self {
        Failure::Runtime(error.to_string())
    }
}

fn css(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> Result<(), Failure> {
    let (mut entry, mut output, mut minified) = (None, None, true);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-o" => output = Some(args.next().ok_or(Failure::Usage)?),
            "--no-minify" => minified = false,
            flag if flag.starts_with('-') => return Err(Failure::Usage),
            _ if entry.is_none() => entry = Some(arg),
            _ => return Err(Failure::Usage),
        }
    }
    let (Some(entry), Some(output)) = (entry, output) else {
        return Err(Failure::Usage);
    };
    let (entry, output) = (Path::new(entry), Path::new(output));

    let bundled = bundle(entry).map_err(|e| Failure::Runtime(e.to_string()))?;
    for warning in &bundled.warnings {
        writeln!(stderr, "warning: {warning}")?;
    }
    for (index, source) in bundled.sources.iter().enumerate() {
        if is_same_file(source, output) {
            return Err(Failure::Runtime(if index == 0 {
                "output would overwrite the entry file".to_string()
            } else {
                format!(
                    "output would overwrite an imported file: {}",
                    source.display()
                )
            }));
        }
    }
    let css = if minified {
        minify(&bundled.css)
    } else {
        bundled.css
    };
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .map_err(|e| Failure::Runtime(format!("{}: {e}", parent.display())))?;
    }
    std::fs::write(output, &css)
        .map_err(|e| Failure::Runtime(format!("{}: {e}", output.display())))?;
    writeln!(stdout, "{} ({} bytes)", output.display(), css.len())?;
    Ok(())
}

fn site(args: &[String], stdout: &mut dyn Write) -> Result<(), Failure> {
    let (mut source, mut output) = (None, None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-o" => output = Some(args.next().ok_or(Failure::Usage)?),
            flag if flag.starts_with('-') => return Err(Failure::Usage),
            _ if source.is_none() => source = Some(arg),
            _ => return Err(Failure::Usage),
        }
    }
    let (Some(source), Some(output)) = (source, output) else {
        return Err(Failure::Usage);
    };
    let report = crate::site::build(Path::new(source), Path::new(output))
        .map_err(|e| Failure::Runtime(e.to_string()))?;
    let plural = |count: usize| if count == 1 { "" } else { "s" };
    writeln!(
        stdout,
        "{output}: {} page{}, {} file{} copied",
        report.pages,
        plural(report.pages),
        report.copied,
        plural(report.copied)
    )?;
    Ok(())
}

fn check(args: &[String], stdout: &mut dyn Write) -> Result<(), Failure> {
    let [dir] = args else {
        return Err(Failure::Usage);
    };
    if dir.starts_with('-') {
        return Err(Failure::Usage);
    }
    let report =
        crate::check::check(Path::new(dir)).map_err(|e| Failure::Runtime(format!("{dir}: {e}")))?;
    for problem in &report.problems {
        writeln!(stdout, "{problem}")?;
    }
    let plural = |count: usize| if count == 1 { "" } else { "s" };
    let (pages, problems) = (report.pages, report.problems.len());
    if problems > 0 {
        return Err(Failure::Runtime(format!(
            "{problems} problem{} in {pages} page{}",
            plural(problems),
            plural(pages)
        )));
    }
    writeln!(
        stdout,
        "{dir}: {pages} page{} checked, no problem",
        plural(pages)
    )?;
    Ok(())
}

fn serve(args: &[String], stdout: &mut dyn Write) -> Result<(), Failure> {
    let (mut dir, mut port) = (None, DEFAULT_PORT);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => {
                port = args
                    .next()
                    .and_then(|p| p.parse().ok())
                    .ok_or(Failure::Usage)?
            }
            flag if flag.starts_with('-') => return Err(Failure::Usage),
            _ if dir.is_none() => dir = Some(arg),
            _ => return Err(Failure::Usage),
        }
    }
    let dir = dir.ok_or(Failure::Usage)?;
    let server = crate::serve::bind(Path::new(dir), port)
        .map_err(|e| Failure::Runtime(format!("{dir}: {e}")))?;
    writeln!(stdout, "http://{}/", server.local_addr())?;
    stdout.flush()?;
    server.run()?;
    Ok(())
}

/// Vrai si les deux chemins désignent le même fichier existant, y compris
/// par un lien symbolique ou un lien physique.
fn is_same_file(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(a), Ok(b)) = (std::fs::metadata(a), std::fs::metadata(b)) {
            return a.dev() == b.dev() && a.ino() == b.ino();
        }
    }
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}
