use clap::{Args, Parser, Subcommand, ValueEnum};
use prakrit_verb::{conjugate, Dialect, Options, Paradigm, Tense, Voice, DIALECTS, TENSES, VOICES};
use std::fs::File;
use std::io::{self, BufRead, BufWriter, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

/// Conjugate Prakrit verb roots (Maharastri, Shauraseni, Magadhi).
///
/// Roots may be written in Harvard-Kyoto or Devanagari. Give them as arguments,
/// in a file (-i), or one per line on standard input.
#[derive(Parser)]
#[command(name = "prakrit-verb", version, args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[command(flatten)]
    args: Conjugate,
}

#[derive(Subcommand)]
enum Command {
    /// Conjugate roots (same as giving no subcommand)
    #[command(visible_alias = "batch")]
    Conjugate(Conjugate),
    /// Read roots at a prompt
    Interactive,
}

#[derive(Args)]
struct Conjugate {
    /// Verb roots
    #[arg(value_name = "ROOT")]
    roots: Vec<String>,

    /// File with one root per line; `#` starts a comment line
    #[arg(short, long, value_name = "FILE")]
    input: Option<PathBuf>,

    /// Write to a file instead of standard output
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Tense or mood; repeat or separate with commas [default: present]
    #[arg(
        short,
        long = "tense",
        alias = "tenses",
        value_enum,
        value_delimiter = ','
    )]
    tense: Vec<TenseArg>,

    /// Dialect; repeat or separate with commas [default: maharastri]
    #[arg(
        short,
        long = "dialect",
        alias = "dialects",
        value_enum,
        value_delimiter = ','
    )]
    dialect: Vec<DialectArg>,

    /// Voice; repeat or separate with commas [default: active]
    #[arg(long = "voice", alias = "voices", value_enum, value_delimiter = ',')]
    voice: Vec<VoiceArg>,

    /// All four tenses and moods
    #[arg(long)]
    all_tenses: bool,

    /// All three dialects
    #[arg(long)]
    all_dialects: bool,

    /// Both voices
    #[arg(long)]
    all_voices: bool,

    /// Every tense, dialect and voice
    #[arg(short, long)]
    all: bool,

    /// Output format [default: table]
    #[arg(short, long, value_enum)]
    format: Option<Format>,

    /// Shorthand for --format json
    #[arg(long, conflicts_with = "format")]
    json: bool,

    /// Script of the generated forms
    #[arg(short, long, value_enum, default_value = "both")]
    script: Script,

    /// Keep a final i/I/u/U of the root instead of changing it to e/o
    #[arg(short, long)]
    keep_final_vowel: bool,
}

#[derive(ValueEnum, Clone, Copy)]
enum TenseArg {
    Present,
    Past,
    Future,
    Imperative,
}

#[derive(ValueEnum, Clone, Copy)]
enum DialectArg {
    Maharastri,
    Shauraseni,
    Magadhi,
}

#[derive(ValueEnum, Clone, Copy)]
enum VoiceArg {
    Active,
    Passive,
}

#[derive(ValueEnum, Clone, Copy, PartialEq)]
enum Format {
    Table,
    Json,
    Csv,
}

#[derive(ValueEnum, Clone, Copy, PartialEq)]
enum Script {
    Hk,
    Devanagari,
    Both,
}

impl From<TenseArg> for Tense {
    fn from(a: TenseArg) -> Self {
        TENSES[a as usize]
    }
}

impl From<DialectArg> for Dialect {
    fn from(a: DialectArg) -> Self {
        DIALECTS[a as usize]
    }
}

impl From<VoiceArg> for Voice {
    fn from(a: VoiceArg) -> Self {
        VOICES[a as usize]
    }
}

fn choose<A: Copy, T: Copy + From<A>>(given: &[A], all: bool, every: &[T]) -> Vec<T> {
    if all {
        every.to_vec()
    } else if given.is_empty() {
        vec![every[0]]
    } else {
        given.iter().map(|&a| T::from(a)).collect()
    }
}

#[derive(serde::Serialize)]
struct Failure {
    line: usize,
    root: String,
    error: String,
}

pub fn run() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Command::Interactive) => interactive().map(|()| true),
        Some(Command::Conjugate(args)) => generate(args),
        None => generate(cli.args),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        // The reader of a pipe went away (e.g. `| head`).
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

/// (line number, root) pairs from arguments, a file, or standard input.
fn read_roots(args: &Conjugate) -> io::Result<Vec<(usize, String)>> {
    fn lines(reader: impl BufRead) -> io::Result<Vec<(usize, String)>> {
        let mut out = Vec::new();
        for (n, line) in reader.lines().enumerate() {
            let line = line?;
            let root = line.trim_start_matches('\u{feff}').trim();
            if !root.is_empty() && !root.starts_with('#') {
                out.push((n + 1, root.to_string()));
            }
        }
        Ok(out)
    }

    let mut roots: Vec<(usize, String)> = args
        .roots
        .iter()
        .enumerate()
        .map(|(n, r)| (n + 1, r.clone()))
        .collect();
    if let Some(path) = &args.input {
        let file = File::open(path)
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        roots.extend(lines(io::BufReader::new(file))?);
    } else if roots.is_empty() {
        let stdin = io::stdin();
        if stdin.is_terminal() {
            return Err(io::Error::other(
                "no verb root given (see --help, or use `interactive`)",
            ));
        }
        roots = lines(stdin.lock())?;
    }
    Ok(roots)
}

/// Returns false if any root was rejected.
fn generate(args: Conjugate) -> io::Result<bool> {
    let tenses: Vec<Tense> = choose(&args.tense, args.all || args.all_tenses, &TENSES);
    let dialects: Vec<Dialect> = choose(&args.dialect, args.all || args.all_dialects, &DIALECTS);
    let voices: Vec<Voice> = choose(&args.voice, args.all || args.all_voices, &VOICES);
    let format = if args.json {
        Format::Json
    } else {
        args.format.unwrap_or(Format::Table)
    };
    let options = Options {
        keep_final_vowel: args.keep_final_vowel,
    };
    let roots = read_roots(&args)?;

    let mut out: BufWriter<Box<dyn Write>> = BufWriter::new(match &args.output {
        Some(path) => Box::new(
            File::create(path)
                .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?,
        ),
        None => Box::new(io::stdout().lock()),
    });

    if format == Format::Csv {
        let columns = match args.script {
            Script::Hk => "forms",
            Script::Devanagari => "devanagari",
            Script::Both => "forms,devanagari",
        };
        writeln!(out, "verb_root,tense,voice,dialect,person,number,{columns}")?;
    }

    let mut failures = Vec::new();
    let mut results = Vec::new();
    for (line, root) in roots {
        for &tense in &tenses {
            for &voice in &voices {
                for &dialect in &dialects {
                    match conjugate(&root, tense, voice, dialect, options) {
                        Ok(p) => match format {
                            Format::Table => write_table(&mut out, &p, args.script)?,
                            Format::Csv => write_csv(&mut out, &p, args.script)?,
                            Format::Json => results.push(to_json(&p, args.script)?),
                        },
                        Err(e) => {
                            // A bad root fails identically in every combination.
                            if failures
                                .last()
                                .is_none_or(|f: &Failure| f.line != line || f.root != root)
                            {
                                eprintln!("error: {root:?}: {e}");
                                failures.push(Failure {
                                    line,
                                    root: root.clone(),
                                    error: e.to_string(),
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    let ok = failures.is_empty();
    if format == Format::Json {
        let doc = serde_json::json!({ "results": results, "errors": failures });
        serde_json::to_writer_pretty(&mut out, &doc)?;
        writeln!(out)?;
    }
    out.flush()?;
    Ok(ok)
}

fn to_json(p: &Paradigm, script: Script) -> io::Result<serde_json::Value> {
    let mut value = serde_json::to_value(p)?;
    let unwanted = match script {
        Script::Hk => Some("devanagari"),
        Script::Devanagari => Some("hk"),
        Script::Both => None,
    };
    if let (Some(key), Some(slots)) = (unwanted, value["forms"].as_array_mut()) {
        for slot in slots.iter_mut().filter_map(|s| s.as_object_mut()) {
            slot.remove(key);
        }
    }
    Ok(value)
}

fn write_table(out: &mut impl Write, p: &Paradigm, script: Script) -> io::Result<()> {
    writeln!(
        out,
        "{} (stem {}) | {}, {}, {}",
        p.root,
        p.base_stem,
        p.tense.as_str(),
        p.voice.as_str(),
        p.dialect.as_str()
    )?;
    for slot in &p.forms {
        if slot.person == "all" {
            writeln!(out, "  all persons and numbers")?;
        } else {
            writeln!(out, "  {} person {}", slot.person, slot.number)?;
        }
        if script != Script::Devanagari {
            writeln!(out, "    {}", slot.hk.join(", "))?;
        }
        if script != Script::Hk {
            writeln!(out, "    {}", slot.devanagari.join(", "))?;
        }
    }
    writeln!(out)
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn write_csv(out: &mut impl Write, p: &Paradigm, script: Script) -> io::Result<()> {
    for slot in &p.forms {
        write!(
            out,
            "{},{},{},{},{},{}",
            csv_field(&p.root),
            p.tense.as_str(),
            p.voice.as_str(),
            p.dialect.as_str(),
            slot.person,
            slot.number
        )?;
        if script != Script::Devanagari {
            write!(out, ",{}", csv_field(&slot.hk.join(", ")))?;
        }
        if script != Script::Hk {
            write!(out, ",{}", csv_field(&slot.devanagari.join(", ")))?;
        }
        writeln!(out)?;
    }
    Ok(())
}

const PROMPT_HELP: &str = "\
Enter: ROOT [tense] [dialect] [voice]   (words after the root in any order)
  tense    present (default), past, future, imperative
  dialect  maharastri (default), shauraseni, magadhi
  voice    active (default), passive
  keep     keep a final i/u of the root
help shows this text, quit leaves.";

fn interactive() -> io::Result<()> {
    let mut out = io::stdout();
    writeln!(out, "{PROMPT_HELP}")?;
    let mut lines = io::stdin().lock().lines();
    loop {
        write!(out, "> ")?;
        out.flush()?;
        let Some(line) = lines.next() else {
            return Ok(());
        };
        let line = line?;
        let mut words = line.split_whitespace();
        let Some(root) = words.next() else { continue };
        match root {
            "quit" | "exit" => return Ok(()),
            "help" | "?" => {
                writeln!(out, "{PROMPT_HELP}")?;
                continue;
            }
            _ => {}
        }
        let mut tense = Tense::Present;
        let mut dialect = Dialect::Maharastri;
        let mut voice = Voice::Active;
        let mut options = Options::default();
        let mut unknown = None;
        for word in words {
            let w = word.to_ascii_lowercase();
            if let Some(&t) = TENSES.iter().find(|t| t.as_str() == w) {
                tense = t;
            } else if let Some(&d) = DIALECTS.iter().find(|d| d.as_str() == w) {
                dialect = d;
            } else if let Some(&v) = VOICES.iter().find(|v| v.as_str() == w) {
                voice = v;
            } else if w == "keep" {
                options.keep_final_vowel = true;
            } else {
                unknown = Some(word);
            }
        }
        if let Some(word) = unknown {
            eprintln!("error: unknown option {word:?}");
            continue;
        }
        match conjugate(root, tense, voice, dialect, options) {
            Ok(p) => write_table(&mut out, &p, Script::Both)?,
            Err(e) => eprintln!("error: {e}"),
        }
    }
}
