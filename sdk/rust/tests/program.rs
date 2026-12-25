#![cfg(feature = "cli")]

mod common;

use std::path::Path;
use std::process::{Command, Output};

use common::*;
use serde_json::{Value, json};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sienna-griddb"))
        .args(args)
        .output()
        .unwrap()
}

/// Runs a command that must succeed, and gives its JSON output.
fn ok(args: &[&str]) -> Value {
    let out = run(args);
    let error = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{args:?}: {error}");
    serde_json::from_slice(&out.stdout).unwrap()
}

fn refused(args: &[&str]) -> String {
    let out = run(args);
    assert_eq!(out.status.code(), Some(1), "{args:?}");
    assert!(out.stdout.is_empty(), "{args:?}");
    String::from_utf8(out.stderr).unwrap()
}

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

#[test]
fn each_command_reads_or_changes_the_database() {
    let (dir, db) = scratch();
    let golden = fixture("case14_NATURAL_UNITS.json");
    let db_text = text(&db);
    let report = ok(&["build", text(&golden), db_text]);
    let python_db = dir.path().join("python.sqlite");
    assert_eq!(report, python_build(&golden, &python_db));
    assert_same_dump(&db, &python_db);

    let document = ok(&["read", db_text]);
    let bus = first(&document, "ACBus");
    let generator = first(&document, "ThermalStandard")["id"].to_string();

    let out = dir.path().join("out.json");
    assert!(run(&["read", db_text, "-o", text(&out)]).status.success());
    assert_eq!(read_json(&out), document);

    let some = ok(&["read", db_text, "--ids", &generator]);
    assert_eq!(
        some["document"]["components"]["ThermalStandard"][0]["id"].to_string(),
        generator
    );
    assert!(!some["missing"].as_array().unwrap().is_empty());

    // The golden document has `ext`, which no column takes.
    let message = refused(&["load", db_text, text(&golden), "--strict"]);
    assert!(message.contains("ext"), "{message}");

    // The document that the database came from changes nothing.
    let same = ok(&["load", db_text, text(&golden)]);
    for key in ["added", "changed", "removed", "absent"] {
        assert_eq!(same[key], json!([]), "{key}");
    }

    let empty = dir.path().join("empty.json");
    let mut fewer = document.clone();
    fewer["components"]["ThermalStandard"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    std::fs::write(&empty, fewer.to_string()).unwrap();
    let preview = ok(&["load", db_text, text(&empty), "--remove", "--preview"]);
    assert_eq!(preview["written"], json!(false));
    assert!(!preview["removed"].as_array().unwrap().is_empty());
    let load = ok(&["load", db_text, text(&empty), "--remove"]);
    assert_eq!(load["written"], json!(true));
    let document = ok(&["read", db_text]);
    let left = document["components"]["ThermalStandard"]
        .as_array()
        .unwrap();
    let removed: Value = generator.parse().unwrap();
    assert!(left.iter().all(|g| g["id"] != removed));
    let generator = left[0]["id"].to_string();

    let fields = dir.path().join("fields.json");
    std::fs::write(&fields, r#"{"base_voltage": 7.5}"#).unwrap();
    let id = bus["id"].to_string();
    let preview = ok(&["update", db_text, &id, text(&fields), "--preview"]);
    assert_eq!(preview["written"], json!(false));
    assert_eq!(ok(&["read", db_text]), document);
    let update = ok(&["update", db_text, &id, text(&fields)]);
    assert_eq!(update["written"], json!(true));
    assert_eq!(update["changed"][0]["fields"][0]["new"], json!(7.5));

    let preview = ok(&["delete", db_text, &generator, "--preview"]);
    assert_eq!(preview["written"], json!(false));
    let message = refused(&["delete", db_text, &id]);
    assert!(message.contains(&format!("-> {id}")), "{message}");
    let delete = ok(&["delete", db_text, &id, "--with-dependents"]);
    assert_eq!(delete["written"], json!(true));
}

#[test]
fn a_refusal_exits_1_and_wrong_use_exits_2() {
    let (dir, db) = scratch();
    let db_text = text(&db);
    let golden = fixture("case14_NATURAL_UNITS.json");
    assert!(refused(&["read", db_text]).contains(db_text));
    assert!(!db.exists());
    assert!(refused(&["build", text(&golden), db_text, "--strict"]).contains("ext"));
    assert!(!db.exists());
    ok(&["build", text(&golden), db_text]);
    refused(&["build", text(&golden), db_text]);
    assert!(refused(&["delete", db_text, "999999"]).contains("999999"));

    // `read -o` never overwrites: the file can be the database itself.
    refused(&["read", db_text, "-o", db_text]);
    ok(&["read", db_text]);

    let file = dir.path().join("fields.json");
    std::fs::write(&file, "[1]").unwrap();
    refused(&["update", db_text, "1", text(&file)]);
    std::fs::write(&file, r#"{"x": 123456789012345678901234567890}"#).unwrap();
    assert!(refused(&["update", db_text, "1", text(&file)]).contains("64 bits"));
    assert!(refused(&["load", db_text, text(&file)]).contains("64 bits"));

    let wrong = [
        &["delete", db_text][..],
        &["read"],
        &["drop", db_text],
        &["build", text(&golden)],
    ];
    for args in wrong {
        assert_eq!(run(args).status.code(), Some(2), "{args:?}");
    }
}

/// The names that SQLite reads as something else than a file.
#[test]
fn a_special_database_name_is_a_file_with_that_name() {
    let dir = tempfile::tempdir().unwrap();
    let document = fixture("case14_NATURAL_UNITS.json");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_sienna-griddb"))
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    };
    for name in [":memory:", "file:case?mode=memory"] {
        run(&["build", document.to_str().unwrap(), name]);
        assert!(
            dir.path().join(name).metadata().unwrap().len() > 0,
            "{name}"
        );
        run(&["read", name]);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_failed_report_says_if_the_change_is_written() {
    let (_dir, db) = scratch();
    let db_text = text(&db);
    let golden = fixture("case14_NATURAL_UNITS.json");
    // Each write to `/dev/full` fails as on a full disk.
    let fail = |args: &[&str]| {
        let full = std::fs::File::options()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_sienna-griddb"))
            .args(args)
            .stdout(full)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        String::from_utf8(out.stderr).unwrap()
    };
    let message = fail(&["build", text(&golden), db_text]);
    assert!(message.contains("the change is written"), "{message}");
    let generator = first(&ok(&["read", db_text]), "ThermalStandard")["id"].to_string();
    let message = fail(&["delete", db_text, &generator, "--preview"]);
    assert!(!message.contains("is written"), "{message}");
    let message = fail(&["delete", db_text, &generator]);
    assert!(message.contains("the change is written"), "{message}");
    refused(&["delete", db_text, &generator]);
}

#[cfg(target_os = "linux")]
#[test]
fn a_failed_read_leaves_no_file() {
    let (dir, db) = scratch();
    let golden = fixture("case14_NATURAL_UNITS.json");
    ok(&["build", text(&golden), text(&db)]);
    let out = dir.path().join("out.json");
    // A file size limit of 64 blocks makes the write fail after the file exists.
    let read = Command::new("sh")
        .args(["-c", r#"trap "" XFSZ; ulimit -f 64; exec "$@""#, "sh"])
        .arg(env!("CARGO_BIN_EXE_sienna-griddb"))
        .args(["read", text(&db), "-o", text(&out)])
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&read.stderr);
    assert_eq!(read.status.code(), Some(1), "{error}");
    assert!(error.contains("File too large"), "{error}");
    assert!(!out.exists());
}

/// The program is killed after its load wrote pages that it did not commit.
#[test]
#[ignore = "needs GRIDDB_CATS; run with --release"]
fn cats_a_killed_load_leaves_the_old_state() {
    let cats = std::env::var("GRIDDB_CATS").unwrap();
    let (dir, db) = scratch();
    ok(&["build", &cats, text(&db)]);
    let mut doc = read_json(Path::new(&cats));
    for objects in doc["components"].as_object_mut().unwrap().values_mut() {
        for object in objects.as_array_mut().unwrap() {
            if let Some(Value::Bool(available)) = object.get_mut("available") {
                *available = !*available;
            }
        }
    }
    let next = dir.path().join("next.json");
    std::fs::write(&next, doc.to_string()).unwrap();
    let before = dump(&db);
    let copy = |name: &str| {
        let to = dir.path().join(name);
        std::fs::copy(&db, &to).unwrap();
        to
    };
    let done = copy("done.sqlite");
    let report = ok(&["load", text(&done), text(&next)]);
    assert!(!report["changed"].as_array().unwrap().is_empty());
    let after = dump(&done);

    // A run proves nothing if the load commits before the kill, or stops before it writes pages.
    // Such a run repeats.
    for attempt in 0..3 {
        let target = copy(&format!("killed{attempt}.sqlite"));
        let mut load = Command::new(env!("CARGO_BIN_EXE_sienna-griddb"))
            .args(["load", text(&target), text(&next)])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let wal = target.with_extension("sqlite-wal");
        let written = loop {
            let size = std::fs::metadata(&wal).map_or(0, |m| m.len());
            if size > 100_000 || load.try_wait().unwrap().is_some() {
                break size;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        };
        load.kill().unwrap();
        load.wait().unwrap();
        let found = dump(&target);
        if found == before && written > 100_000 {
            println!("killed with {written} bytes in the WAL");
            let report = ok(&["load", text(&target), text(&next)]);
            assert!(!report["changed"].as_array().unwrap().is_empty());
            return;
        }
        assert!(
            found == before || found == after,
            "the killed load left a part of its changes"
        );
    }
    panic!("no kill came after the load wrote pages and before it committed");
}
