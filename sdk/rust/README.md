# sienna-griddb-tools (Rust)

Creates a SiennaGridDB SQLite database, inserts a SiennaSchemas document,
reads it back, loads new versions, updates and deletes objects.
The crate contains its own SQLite. It reads the SQL from `schema/insert_manifest.json`.

## Library

```rust
use sienna_griddb_tools::GridDb;

let mut db = GridDb::create(Path::new("case.sqlite"))?;
let report = db.insert_document(&document, false)?; // `true`: strict
```

| Function | Does |
| --- | --- |
| `GridDb::create` | Makes a new database in WAL mode. It never overwrites a file. |
| `GridDb::open`, `open_read_only` | Refuses another `user_version` or `application_id`. Keeps the journal mode. |
| `insert_document` | Inserts all of the document, or nothing. |
| `insert_file` | As `insert_document`. It also records the time series file beside the document. |
| `read_document` | Gives the whole database as a document, in normal form. |
| `read_objects` | Gives some objects and all that belongs to them. `missing` lists the other ids that they refer to. |
| `load_version` | Makes the database equal to a new version of its document. See "Load a new version". |
| `update` | Changes fields of one object. See "Update". |
| `delete` | Deletes objects and all that belongs to them. See "Delete". |
| `normal_form` | Gives the normal form of one object or row. |
| `read_json` | Reads a JSON file. It refuses an integer that does not fit in 64 bits. |

The report has the same form as that of the other SDKs: `inserted`, `skipped_fields`, `unsupported`.

A write waits 5 s for another program that writes. Then it fails with `Error::Busy`.

`strict` refuses data that the database cannot store. It accepts `time_series_values`: the crate
never stores values, so the report only counts these series.

The program needs the default feature `cli`. A library user can set `default-features = false`.

## Read

The read gives the normal form. Two objects are equal if their normal forms are equal.

- A field without a value is absent. `null` fields are absent.
- The defaults of the database are there, for example `parameter_units` of a line.
- A `number` has a point (`1.0`). An `integer` has no point. The type comes from SiennaSchemas.
  In data without a type, for example `geo_json`, each number has a point.
- `-0.0` comes back as `0.0`.
- Each section that the document schema requires is there, also when empty.
- Objects come sorted by type and id.

`read_objects` gives a membership row if the row names one of the asked ids.
The read does not give the rows of `hydro_reservoir_connections`: no document section holds them.
If the database has an object that the crate cannot read, the read fails.

## Load a new version

```rust
let options = LoadOptions::default(); // `remove`, `strict`
let report = db.load_version(&document, options, Run::Preview)?;
```

The document is a full document. It holds each object that it refers to.
The crate compares the normal forms by id.

- A new id is added. A changed object is updated. An equal object is not touched.
- Objects and rows that the document lacks are in `absent`. With `remove`, they are deleted and are in `removed`.
  A missing or `null` section is an empty section.
- A series is the same if its owner, category, type, name, resolution, interval and features are the same.
  It keeps the id in the database. References in cost data move to that id.
- The load refuses: another type for an id; a type and name with another id, while that object stays;
  a reference to an object that the document does not hold; another series file while old series stay;
  a change of a series with stored values; an object that the database deletes with a removed one
  (a circuit goes with its transformer).
  It also refuses a name or a circuit that an object holds, while that object stays.
- The load refuses a reference in cost data that names a series that the document does not hold,
  if the database keeps a series with this id. A new series never gets an id that such a reference names.
- `Error::Conflicts` lists each item that stops the load, with the reason.
- A circuit or a name can move from one object to another. With `remove`, it can move from a removed object.

## Update

```rust
let report = db.update(7, fields.as_object().unwrap(), Run::Write)?; // {"rating": 7.5}
```

- Each given field replaces the field of the object. `null` removes an optional field.
- The update refuses: `id`; an unknown field; `null` for a required field; a reference to nothing.
- A rename is refused while a field holds the old name and no other object has that name.

## Delete

```rust
let report = db.delete(&[7], false, Run::Preview)?; // `Run::Write` writes
```

- An object that stays and needs a deleted one refuses the delete. The error lists each reference.
  With `with_dependents`, that object is deleted too.
- A field that the schema does not require is cleared. An id in a list or in JSON data is taken out.
- Membership rows and time series descriptions of a deleted object go with it.
- A transformer takes its circuits. An arc, plant or supplemental attribute goes with its last user.
- A name leaves the places that hold names, if no object that stays has it.
- A series with stored values refuses the delete. The crate cannot remove values.
- Each key `association_id` or `*_association_id`, at any depth of the stored JSON, is a reference
  to a series. This also applies to a free key, for example in `geo_json`.
- The refusal names the series.
- The series of a reserve bid has the name of the reserve. A delete of the reserve keeps this series.

The report names each removed object and row, and each changed field with its old and new value.

## Program

```sh
cargo build --release      # the program is target/release/sienna-griddb
```

If `CARGO_TARGET_DIR` is set, the program is in that directory.

| Command | Does |
| --- | --- |
| `build DOC.json OUT.sqlite [--strict]` | Creates a database, inserts the document, prints the insert report. |
| `read DB [-o FILE] [--ids 1,2]` | Prints the document. With `--ids`, prints `document` and `missing`. |
| `load DB DOC.json [--remove] [--strict] [--preview]` | Loads a new version. |
| `update DB ID FIELDS.json [--preview]` | Changes fields of one object. |
| `delete DB ID.. [--with-dependents] [--preview]` | Deletes objects. |

`load`, `update` and `delete` print the change report. With `--preview` they write nothing, and
`written` is `false`. `read -o` does not overwrite a file.

Output is JSON on stdout. Exit code 0: done. 1: refused or failed, with the reason on stderr.
2: wrong use. A refused command leaves the database as it was.

`build`, `load`, `update` and `delete` write before they print. If the print fails, for example on
a full disk, the exit code is 1 and the message starts with `the change is written`. Do not run
the command again. `read -o` removes its file if the write fails.

The examples below use `test/fixtures/insert/case14_NATURAL_UNITS.json` as `system.json`.

### Build and read

```console
$ sienna-griddb build system.json case.sqlite
{
  "inserted": {
    "ACBus": 22,
    "Arc": 31,
    ...
    "supplemental_attributes": 8
  },
  "skipped_fields": {},
  "unsupported": {
    "ext": 1
  }
}
$ sienna-griddb read case.sqlite -o full.json
$ sienna-griddb read case.sqlite --ids 38
{
  "document": {
    "combined_cycle_associations": [],
    "components": {
      "ThermalStandard": [
        {
          ...
          "bus": 3,
          ...
          "id": 38,
          "name": "generator-101-1",
          ...
        }
      ]
    },
    ...
  },
  "missing": [
    3
  ]
}
```

### Update and load

```console
$ echo '{"rating": 0.25}' > fields.json
$ sienna-griddb update case.sqlite 38 fields.json
{
  "added": [],
  "changed": [
    {
      "item": {
        "kind": "ThermalStandard",
        "id": 38,
        "name": "generator-101-1",
        "key": null
      },
      "fields": [
        {
          "field": "rating",
          "old": 14140.721410168579,
          "new": 0.25
        }
      ]
    }
  ],
  "removed": [],
  "absent": [],
  "not_stored": {
    "inserted": {},
    "skipped_fields": {},
    "unsupported": {}
  },
  "written": true
}
$ sienna-griddb load case.sqlite system.json --preview
{
  "added": [],
  "changed": [
    {
      "item": {
        "kind": "ThermalStandard",
        "id": 38,
        "name": "generator-101-1",
        "key": null
      },
      "fields": [
        {
          "field": "rating",
          "old": 0.25,
          "new": 14140.721410168579
        }
      ]
    }
  ],
  "removed": [],
  "absent": [],
  "not_stored": {
    "inserted": {},
    "skipped_fields": {},
    "unsupported": {
      "ext": 1
    }
  },
  "written": false
}
```

### Delete

```console
$ sienna-griddb delete case.sqlite 3 --preview
objects that stay need what the delete removes:
  StandardLoad id=25 name=load1011: bus -> 3
  ThermalStandard id=38 name=generator-101-1: bus -> 3
  ThermalStandard id=39 name=generator-101-2: bus -> 3
  Arc id=45: from_id -> 3
  Arc id=47: from_id -> 3
  SwitchedAdmittance id=117 name=101-1: bus -> 3
$ sienna-griddb delete case.sqlite 46 --preview
{
  "added": [],
  "changed": [],
  "removed": [
    {
      "kind": "Arc",
      "id": 45,
      "name": null,
      "key": null
    },
    {
      "kind": "Line",
      "id": 46,
      "name": "BUS 101-BUS 102-i_1",
      "key": null
    }
  ],
  "absent": [],
  "not_stored": {
    "inserted": {},
    "skipped_fields": {},
    "unsupported": {}
  },
  "written": false
}
$ sienna-griddb delete case.sqlite 999
the database has no object with the id 999
```

## Limits

Data:

- The crate does not store values of time series. The report counts these series under
  `time_series_values`. The crate cannot remove or change a series that has stored values.
- Dynamic models have no tables. The report names such data.
- The crate does not load portfolios (`base_system_file`), and does not accept a bundle directory.
- Each object must have an `id`.
- A plant name that is not a text is refused. The Python SDK stores it as text.
- A time series feature `-0.0` is stored as `0.0` with the hash of `-0.0`. It comes back as `0.0`,
  which has another hash. Two series that differ only in this sign cannot be loaded.
- No document section holds `hydro_reservoir_connections`. A read does not give these rows.
  A delete of their objects removes them, and the report lists them.
- The series of a reserve bid has the name of the reserve, and no field holds this link.
  A delete or a rename of the reserve does not change this series.

Numbers:

- `-0.0` comes back as `0.0`.
- In data without a type, for example `geo_json`, a whole number comes back with a point.
- `read_json` and `insert_file` refuse a JSON integer that does not fit in 64 bits.
  `insert_document` and `load_version` cannot: the parser of the caller already made it a
  floating-point number.
- The insert refuses an integer that a number column cannot hold exactly, for example `2^53 + 1`.
  The other SDKs round it.
- `AggregateTransportTechnology.line_loss` is a number in a text column. Its last digits depend on
  the SQLite version of the writer. Thus Rust and Python can store different text.

Operations:

- SQLite permits one writer at a time.
- `create` sets WAL mode. Copy the file only after each program closed it.
- A database that another SDK made has another journal mode. `open` keeps it. Thus its readers
  wait during a write, and a reader can make a write fail with `Error::Busy`.
- Each write is one transaction of the crate. A caller cannot put two writes in one transaction.
- If a `build` is killed, it leaves an empty database. Delete the file and build again.
- A preview does not run the checks of the commit. A write can fail after a preview that passed.
- A series that `load_version` adds has no path of a time series file.
- The other SDKs have their own insert. A test keeps the databases equal.

## Tests

```sh
python3 ../../test/prepare_fixtures.py   # the golden documents
cargo test
GRIDDB_CATS=/path/CATS_griddb.json cargo test --release cats -- --ignored --nocapture
```

The tests compare with the Python SDK. Thus they need `python3` and `power-openapi-models`.
Put `power-openapi-models` inside the repository, as CI does, or beside it.
