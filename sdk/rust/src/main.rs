#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde::Serialize;
use sienna_griddb_tools::{ChangeReport, GridDb, InsertReport, LoadOptions, Run, read_json};

/// Operations on a SiennaGridDB database. Exit 0: done. 1: refused. 2: wrong use.
#[derive(Parser)]
#[command(name = "sienna-griddb")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a database and insert one document; print the report.
    Build {
        document: PathBuf,
        out: PathBuf,
        /// Refuse a document with data that the database cannot store.
        #[arg(long)]
        strict: bool,
    },
    /// Print the database, or some of its objects, as a document.
    Read {
        db: PathBuf,
        /// Write to a new file. An existing file is not overwritten.
        #[arg(short)]
        out: Option<PathBuf>,
        /// Only these objects, with all that belongs to them.
        #[arg(long, value_delimiter = ',')]
        ids: Option<Vec<i64>>,
    },
    /// Make the database equal to a new version of its document.
    Load {
        db: PathBuf,
        document: PathBuf,
        /// Delete the objects and rows that the document lacks.
        #[arg(long)]
        remove: bool,
        /// Refuse a document with data that the database cannot store.
        #[arg(long)]
        strict: bool,
        /// Report the changes and write nothing.
        #[arg(long)]
        preview: bool,
    },
    /// Replace fields of one object. `null` removes a field.
    Update {
        db: PathBuf,
        id: i64,
        /// A JSON object: {"field": value}.
        fields: PathBuf,
        /// Report the changes and write nothing.
        #[arg(long)]
        preview: bool,
    },
    /// Delete objects and all that belongs to them.
    Delete {
        db: PathBuf,
        #[arg(required = true)]
        ids: Vec<i64>,
        /// Delete also the objects that need these objects.
        #[arg(long)]
        with_dependents: bool,
        /// Report the changes and write nothing.
        #[arg(long)]
        preview: bool,
    },
}

fn run_of(preview: bool) -> Run {
    if preview { Run::Preview } else { Run::Write }
}

fn build(document: &Path, out: &Path, strict: bool) -> sienna_griddb_tools::Result<InsertReport> {
    let mut db = GridDb::create(out)?;
    db.insert_file(document, strict).inspect_err(|_| {
        drop(db);
        // A failed build leaves no schema-only file to block the next run.
        if let Err(e) = std::fs::remove_file(out) {
            eprintln!("{}: {e}", out.display());
        }
    })
}

fn print(value: &impl Serialize, out: Option<&Path>) -> Result<(), Box<dyn Error>> {
    let writer: Box<dyn Write> = match out {
        Some(path) => {
            Box::new(File::create_new(path).map_err(|e| format!("{}: {e}", path.display()))?)
        }
        None => Box::new(std::io::stdout().lock()),
    };
    let mut writer = BufWriter::new(writer);
    let written = serde_json::to_writer_pretty(&mut writer, value)
        .map_err(std::io::Error::from)
        .and_then(|()| writeln!(writer))
        .and_then(|()| writer.flush());
    match written {
        // The reader of a pipe, for example `head`, has all that it wants.
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
        Err(e) => {
            drop(writer);
            // A partial file would block the next run.
            if let Some(path) = out
                && let Err(remove) = std::fs::remove_file(path)
            {
                eprintln!("{}: {remove}", path.display());
            }
            Err(e.into())
        }
        Ok(()) => Ok(()),
    }
}

/// Prints the report of a command that is already committed, if `written`.
fn print_report(value: &impl Serialize, written: bool) -> Result<(), Box<dyn Error>> {
    print(value, None).map_err(|e| {
        if written {
            format!("the change is written; the report failed: {e}").into()
        } else {
            e
        }
    })
}

fn print_change(report: &ChangeReport) -> Result<(), Box<dyn Error>> {
    print_report(report, report.written)
}

fn execute(command: Command) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Build {
            document,
            out,
            strict,
        } => print_report(&build(&document, &out, strict)?, true),
        Command::Read { db, out, ids } => {
            let db = GridDb::open_read_only(&db)?;
            match ids {
                Some(ids) => print(&db.read_objects(&ids)?, out.as_deref()),
                None => print(&db.read_document()?, out.as_deref()),
            }
        }
        Command::Load {
            db,
            document,
            remove,
            strict,
            preview,
        } => {
            let document = read_json(&document)?;
            let options = LoadOptions { remove, strict };
            let report = GridDb::open(&db)?.load_version(&document, options, run_of(preview))?;
            print_change(&report)
        }
        Command::Update {
            db,
            id,
            fields,
            preview,
        } => {
            let value = read_json(&fields)?;
            let Some(object) = value.as_object() else {
                return Err(format!("{}: not a JSON object", fields.display()).into());
            };
            let report = GridDb::open(&db)?.update(id, object, run_of(preview))?;
            print_change(&report)
        }
        Command::Delete {
            db,
            ids,
            with_dependents,
            preview,
        } => {
            let report = GridDb::open(&db)?.delete(&ids, with_dependents, run_of(preview))?;
            print_change(&report)
        }
    }
}

fn main() -> ExitCode {
    match execute(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
