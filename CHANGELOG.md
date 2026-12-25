# Changelog

All notable changes to SiennaGridDB are documented here. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); this project versions the
schema itself through `PRAGMA user_version`. From 0.5.0 it encodes the SiennaSchemas
release as MAJOR*10000 + MINOR*100 + PATCH.

## [Unreleased]

A database of an earlier revision does not have the new table and columns: build it again from
its document. `PRAGMA user_version` stays 601.

### Schema

- `PRAGMA application_id = 1397161985` names revision 1 of the database form.
- New table `system_settings`, with at most one row: `name`, `description`, `frequency` (Hz)
  and `time_series_storage_file`.
- `two_winding_transformers` and `three_winding_transformers` get `admittance_units`. The unit
  registry gives the unit of `magnetizing_shunt` for each of its values.
- `balancing_topologies` gets `power_units`.
- `discrete_controlled_ac_branches` gets `available`.

### SDKs

- New Rust crate `sdk/rust` (`sienna-griddb-tools`) and program `sienna-griddb`: build a database,
  read it, load a new version of its document, update one object and delete objects. The same
  document gives the same database as the Python SDK does. Its `strict` accepts time series,
  because it never stores their values.
- Open and insert refuse a database with another `application_id`.
- A new time series never gets an id that a stored reference names and no series has.
- The first document that a database stores writes `system_settings`. A later document reports its
  document fields under `unsupported.document_fields`.
- A field with no column (`dynamic_injector`) is now in `skipped_fields`.
- Nothing is dropped without a report, and `strict` fails on each of these:
  - an unknown document key, in `skipped_fields.document`;
  - an unknown field of an association row or a time series row, under the name of its section;
  - an unknown key of a field that is split over columns (`Y`, `capital_costs`, `flow_limits`),
    as `field.key`;
  - a `schema_version` other than the schema release, in `unsupported.schema_version`;
  - a `data_source`, in `unsupported.data_source`.
- A `-0.0` in a number column is stored as `0.0`.

### Breaking

- `balancing_topologies.power_units` is NOT NULL and has no default. A `LoadZone` without
  `power_units` now fails, and so does SQL of other programs that does not give the column.

### Insert manifest

- New keys, for programs that read, compare and delete. The present keys keep their meaning.
- `components.<type>.on_clear` gives the fields to reset when a program clears a reference.

## [0.6.0] - 2026-12-19

Built from SiennaSchemas v0.6.1. `PRAGMA user_version = 601`. A database built from 0.5.x
does not read at 0.6.0: build it again from a 0.6 document.

### Schema

- Setpoints replace the solved power flow state.
  - `active_power` and `reactive_power` are `active_power_setpoint` and
    `reactive_power_setpoint` on `thermal_generators`, `renewable_generators`,
    `hydro_generators`, `storage_units` and `sources`. They are nullable and have no default:
    `NULL` means that the source gives no setpoint.
  - `renewable_generators.power_factor` is `power_factor_setpoint`, nullable, in [0, 1].
  - `synchronous_condensers.reactive_power` is `reactive_power_setpoint`. The table gets
    `control_mode` and `reactive_power_range_limits`.
  - `transmission_interchanges.active_power_flow` is `scheduled_transfer`.
  - `switched_admittance.solved_admittance` is `admittance_setting`.
  - `interconnecting_converters` gets `reactive_power_setpoint`. `dc_control` and `ac_control`
    are required and have no default; `UNDEFINED` is a value of each.
  - The attribute `active_power_pump` is `active_power_pump_setpoint`, and the VSC attributes
    `reactive_power_from` and `reactive_power_to` are `reactive_power_setpoint_from` and
    `reactive_power_setpoint_to`.
- Removed the solved state: `active_power_flow` and `reactive_power_flow` on
  `transmission_lines`, `generic_arc_impedances`, `series_compensators`,
  `transformer_circuits` and `tmodel_hvdc_lines`; the bus `angle` and `magnitude`; `interconnecting_converters.active_power` and `dc_voltage_setpoint`;
  `facts_control_devices.reactive_power_required`; and the attributes `dc_current`,
  `rectifier_delay_angle` and `inverter_extinction_angle`.
- `two_terminal_hvdc_lines.active_power_flow` is removed. The generic line's
  `active_power_setpoint` is an attribute, because LCC and VSC lines have no such field.
- `LogicalGenerationUnit` rows go in `thermal_generators`. `HybridPowerPlant` rows go in
  `plants`, with their members in `plant_associations`. `HybridSystem` is removed.
- `FuelCurve` is `EnergyInputCurve`. The `operation_cost` CHECKs on `thermal_generators` and
  `hydro_generators` accept `variable_cost_type` `ENERGY_INPUT` (was `FUEL`), and an
  `EnergyInputCurve` must have an `energy_input_cost`: a number, or an object with an integer
  `association_id`. The CHECKs reject all other shapes.
- The `production_cost` conventions of an `EnergyInputCurve` use `energy_input_units` as the
  second discriminator. Each of the five input units (`MMBtu`, `GJ`, `L`, `m3`, `km3`) has a
  convention: a rate per hour for `INPUT_OUTPUT`, and an amount per MWh for `INCREMENTAL` and
  `AVERAGE_RATE`. The per-MWh volume units use the quantity kind `VolumePerEnergy`.
- The `column_units` view shows `discriminator_column_2` and `discriminator_value_2`. Each row
  of the view is now unique.
- The `inflow`, `outflow` and `spillage_limits` of a `HEAD` reservoir are in `m3/s` (was
  `m/s`).
- AC buses and DC buses have their own tables: `ac_buses` (`ACBus`) and `dc_buses` (`DCBus`).
  `balancing_topologies` keeps only `LoadZone`. The `voltage_setpoint` and `voltage_limits`
  conventions are pu of `base_voltage` on `ac_buses` and kV on `dc_buses`. `number` is
  `NOT NULL` on both bus tables.
- Each bus foreign key references the table of its bus type: `dc_bus` references `dc_buses`,
  and the other bus columns (`balancing_topology`, `remote_regulated_bus`, `regulated_bus`
  and `star_bus`) reference `ac_buses`. A device row can no longer name a DC bus or a load
  zone as its AC bus.
- The VSC attributes `remote_regulated_bus_from` and `remote_regulated_bus_to` of
  `two_terminal_hvdc_lines` list `ac_buses` ids. Triggers on `attributes`, not foreign keys,
  reject other ids and block the delete of a listed bus.
- `dangling_time_series_references` no longer reads `fuel_cost_time_series`. An
  `energy_input_cost` time series is an `association_id`.

### Insert SDKs

- The Python, Julia and TypeScript SDKs no longer treat `fuel_cost_time_series` as a time
  series reference.
- The Julia SDK requires PowerOpenAPIModels 0.6. CI tests the SDKs against PowerOpenAPIModels
  at `8faf128` (0.6.1) and power-openapi-models at v0.6.1 (`81a1e67`).

## [0.5.0] - 2026-11-16

Built from SiennaSchemas v0.5.0. `PRAGMA user_version = 500`.

### Schema

- `PRAGMA user_version = 500`. `user_version` now tracks the SiennaSchemas release in
  `.schema-version`, as MAJOR*10000 + MINOR*100 + PATCH (v0.5.0 is 500). Before, it was a
  counter that each schema change incremented: v0.4.0 had 7, and `main` reached 15 before
  this release. `bump_version.py` sets the value from the schema tag, and a test makes sure
  that the built database agrees with `.schema-version`. The SDKs refuse a database that has
  a counter value.
- Generated JSON defaults use RFC 8785 text, as the SDKs write it (`"fixed":0`, not `0.0`).
- A regulated bus is a bus ID (SiennaSchemas #108). A nullable `remote_regulated_bus` column,
  a foreign key to `balancing_topologies`, replaces `regulated_bus_number` and
  `remote_bus_control` on the devices that regulate voltage. It cannot equal the device's own
  bus. `transformer_circuits` gets `regulated_bus` and `regulated_bus_orientation`. On
  `two_terminal_hvdc_lines`, `remote_regulated_bus_from` and `remote_regulated_bus_to` are
  attributes, and their bus cannot be deleted.
- The AC voltage setpoint is on the bus (SiennaSchemas #101, #102):
  `balancing_topologies.voltage_setpoint`, in pu of `base_voltage`. It is gone from
  `facts_control_devices` (with its `parameter_units`), `interconnecting_converters` and the
  VSC attributes.
- `series_compensators` is a fixed device (SiennaSchemas #124): a `bypassed` 0/1 column replaces
  `control_mode`, `reactance_limits` and `active_power_flow_setpoint`.
- `discrete_controlled_ac_branches` gets `rating_b` and `rating_c` (SiennaSchemas #111).
- `generic_arc_impedances` drops `parameter_units`: `r` and `x` are always pu (SiennaSchemas #126).
- `time_series_associations.per_unit_of`, and `per_unit_of` is a reserved feature key
  (SiennaSchemas #112, infrastore 0.17).
- A portfolio has no `financial_data` section: SiennaSchemas moves its discount, inflation and
  interest rates into each technology's `financial_data` column, and the base year to the
  consuming model. The insert SDKs no longer report the section.
- `storage_technologies.storage_tech` defaults to `OTHER_CHEM`, following the schema.
- `entity_type_tables` pairs each entity type with its table, and an `entities` row must use
  that pair. `entity_types` is STRICT and its rows cannot change.
- The type labels on `attributes`, `supplemental_attributes`, `plants` and
  `supplemental_attribute_associations` must equal the owner's `entity_type`.
- An id attribute (`out_of_area_load_ids`, the HydroReservoir turbine and reservoir lists, the
  VSC `remote_regulated_bus_from` and `remote_regulated_bus_to`) names only rows of its target
  table, on insert and update.
- Deleting a transformer deletes its circuits. A name owned by another row cannot be taken,
  so `INSERT OR REPLACE` cannot delete a row without its delete triggers.
- `time_series_stores.id` is AUTOINCREMENT; `time_series_associations.id` must be above 0.
- `feature_sets` keeps a value only in the column its `value_kind` names; attribute names
  that differ only in case collide; `json_valid` on the capital cost columns and
  `percentiles_json`; an interchange needs two different areas.
- `operational_data` reads the typed limit and cost columns. `interface_direction_violations`
  lists a name that matches two members.

### Insert SDKs

- A document that fails its commit checks (a deferred foreign key) rolls back and raises
  `InsertError`; before, the transaction stayed open and later inserts were lost on close.
- An insert refuses a database whose `user_version` differs from the manifest's.
- NaN and Infinity raise in every SDK; Python stored them as NULL or invalid JSON.
- Python `insert_model` stores the wire field names (`from`, not `from_`).
- The series id offset is read inside the savepoint, and each store tags only its own rows.
  A time series association id below 1 raises.
- A dangling-reference report names the id in the document, not the stored one.
- `open_database` does not create a missing file; a failed CLI build deletes its output.
- Julia waits 5 s on a locked database and has `get_inserted`, `get_skipped_fields` and
  `get_unsupported`. The TypeScript CLI accepts `--time-series`.
- Every SDK writes JSON text in RFC 8785 (JCS) form, so a document stores the same bytes from
  any SDK, and the parity dumps compare that text as stored.
- TypeScript `insertFile` and the new `parseJson` keep a feature written as `2030.0` a Float
  in `features_hash`, as infrastore does.
- The time series extensions need InfraStore 0.17 (Julia `InfraStore = "0.17"`, Python
  `infrastore>=0.17.0`).

## [0.4.0] - 2026-11-02

Built from SiennaSchemas v0.4.0. `PRAGMA user_version = 7`.

### Schema

- `PRAGMA user_version = 6`.
- Every foreign-key column has an index. `scripts/generate_sql_schema.py` emits one for each
  generated column with `references`, and `schema.sql` adds the four hand-written ones that
  reference `entities`. Before, a bus delete scanned every device table for its cascade.
- A cost payload without its `cost_type` key fails the discriminator CHECK. Before, the missing
  key read as NULL, and a CHECK that evaluates to NULL passes. The `sources.operation_cost`
  default now carries `"cost_type": "IMPORTEXPORT"`.
- An update of `arcs.from_id` or `arcs.to_id` re-checks the AC/DC domain of every branch on that
  arc. Before, only an insert or update of the branch row was checked.
- The `id` of a generated table cannot change. Before, an update could re-parent the row onto
  an entities row of another subtype.
- The lookup tables `entity_types`, `prime_mover_types`, `fuels` and `storage_technology_types`
  are seeded in the generated region of `schema.sql`. Before, a database built from the SQL
  alone rejected every generator insert on its foreign keys until an insert SDK seeded them.
- `loads.base_power` must be positive, like every other `base_power`.
- `hydro_reservoir_connections` must connect `hydro_reservoirs`, `hydro_generators` or
  `storage_units` rows. Before, any two entities connected.
- A `time_series_associations.owner_type` must be its owner's `entities.entity_type`, a
  `Component` owner cannot be a supplemental attribute or plant, and a `Scenarios` row needs
  `scenario_count`.
- New index `idx_attributes_name` on `attributes (name, TYPE)`: triggers and views select by name.
- Removed `uq_ts_assoc`: `uq_ts_assoc_coalesced` rejects every row it rejected.

### Insert SDKs

- Every insert turns on `PRAGMA foreign_keys`, so a connection the caller opened with the raw
  driver still checks them. Inside an open transaction the PRAGMA has no effect, so the insert
  raises `InsertError` instead of writing unchecked rows.
- An invalid or missing supplemental attribute id, or a `components` entry that is not a list,
  raises `InsertError` in all three SDKs. Before, each SDK raised its own exception type.
- The TypeScript SDK rejects an integer id beyond 2^53: `JSON.parse` has already rounded it.

## [0.3.0] - 2026-10-27

Built from SiennaSchemas v0.3.0. `PRAGMA user_version = 5`.

### Breaking

- The DC current conventions are in kA, not A: `dc_current`, `max_dc_current`,
  `max_dc_current_from`, `max_dc_current_to`, `current_transfer_setpoint`, and
  `tmodel_hvdc_lines.base_current`. A 0.2 database holds these values 1000 times too large;
  rebuild it.
- The hydro `efficiency` attribute is a `Fraction`, not `Dimensionless`.

### Schema

- New table `series_compensators` (`SeriesCompensator`): a series capacitor or reactor, a
  TCSC, or an SSSC on an AC arc. `DISPATCHABLE` and `ACTIVE_POWER_FLOW` require
  `reactance_limits`; `ACTIVE_POWER_FLOW` also requires `active_power_flow_setpoint`.
- New attributes: `rated_dc_voltage` and `rated_ac_voltage` on `InterconnectingConverter`,
  and `scheduled_net_interchange` and `out_of_area_load_ids` on `Area`.
- A load listed in an `Area`'s `out_of_area_load_ids` cannot be deleted. Remove it from the
  list first. `attribute_references` in `sql_codegen_map.json` generates the trigger.
- `interval_alignment` is a reserved `feature_sets.key`.
- `scripts/generate_sql_schema.py` writes the per-table triggers into a marked region of
  `schema/triggers.sql`: entity-existence and delete triggers for every generated table, and
  the arc-domain triggers of each table with `arc_domain` in `sql_codegen_map.json`. A new
  table no longer needs hand-written triggers.
- New views `interface_member_tables` and `branch_names`, generated into
  `schema/views.sql` from `interface_member` in `sql_codegen_map.json`. The service
  association triggers and `interface_branch_directions` read them in place of hard-coded
  table lists.
- Every AC arc-domain error now ends with "use tmodel_hvdc_lines for DC-network branches".

### Unit registry

- `scripts/check_units_sync.py --psy-path` checks one more rule: a schema property with a fixed
  non-power unit (A, kA, ...) whose PowerSystems field converts by the power base. The check
  fails when GridDB stores the field, and warns when it does not.

### Fixed

- The schema update workflow no longer commits its SiennaSchemas checkout as a gitlink.
- The schema update workflow regenerates `schema/insert_manifest.json`. Before, the insert
  SDKs kept the previous `schema_user_version` and refused the new database.

## [0.2.0] - 2026-10-13

Built from SiennaSchemas v0.2.0 (`.schema-version`). `PRAGMA user_version = 3`.

### Breaking

- The component tables follow SiennaSchemas 0.2. There is no migration from a 0.1
  database; rebuild it. These columns are gone:
  `interconnecting_converters.{ac_setpoint, dc_setpoint, parameter_units, rmpct}`,
  `switched_admittance.admittance_limits`, `tmodel_hvdc_lines.parameter_units`,
  `transformer_circuits.{control_limits, controlled_quantity_limits}`,
  `two_terminal_hvdc_lines.{active_power_limits_from, active_power_limits_to}`.
- `schema/generated_schema.sql` is removed. The generated tables are now in `schema/schema.sql`.

### Schema

- `scripts/generate_sql_schema.py` writes the component tables into a marked region of
  `schema/schema.sql`. Generation is closed-world: it fails when a schema file has no table
  and no exclusion in `schema_map.json`, or a property has no disposition in
  `sql_codegen_map.json`. Dynamics components stay excluded.
- New tables: `reserves` (`OnlineReserve`, `OfflineReserve`, `GroupReserve`),
  `transmission_interfaces`, and `service_associations` for service membership.
- New views: `service_contributors`, `interface_branch_directions`,
  `interface_direction_violations`, `service_bid_offers`, `service_bids`,
  `service_offer_violations`.
- The storage `capital_costs` decomposition stores `interconnection_cost`. Before, an insert lost it.
- The `load_zone` foreign key is `DEFERRABLE INITIALLY DEFERRED`, so a bus row can come
  before its `LoadZone` row.
- A trigger rejects changes to `entities.entity_table` and `entities.entity_type` after insert.
- The production-cost CHECKs accept `MarketBidCost`, `MarketBidTimeSeriesCost` and
  `ImportExportTimeSeriesCost`.

### Unit registry

- The generator derives the conventions of generated columns and attribute-channel
  properties from the schemas' unit annotations. 42 quantity kinds, 67 allowed units,
  534 column conventions, 9 basis rules.
- Attribute units are checked per component. A `HydroPumpTurbine` efficiency row now inserts.

### Release tooling

- `update-schema.yml` opens a regeneration PR on each SiennaSchemas release.

### Known limitations

- Create-only. `schema.sql` drops every table before it creates them.
- 50 SiennaSchemas components have a table. `schema/schema_map.json` lists the excluded
  ones: dynamics, investment requirements, demand-side and colocated technologies, `AGC`,
  `HybridSystem`, `BilateralTransaction`, `GenericArcImpedance` and `VoltageControlAssociation`.
- No PowerSystems `System` converter in either direction.
- Foreign keys are off unless the consumer sets `PRAGMA foreign_keys = ON` on each connection.
- 4 of 55 tables are not `STRICT`: `entity_types`, `attributes`, `supplemental_attributes`, `plants`.

## [0.1.0] - 2026-09-11

First release. `PRAGMA user_version = 1`.

The schema version restarts at 1 for the first public release; the 14-19 ladder that
ran through the development stack was internal history and carries no meaning for a
consumer. Every later schema or registry change bumps it from here.

### Schema

- 52 tables mirroring the PowerSystems data model, with `entities` as the supertype
  every component row also has a row in.
- 127 triggers enforcing entity existence, delete cascades, arc AC/DC domains, hydro
  topology, and unit validity on both columns and `attributes` rows.
- Explicit per-row unit basis: `parameter_units` / `power_units` discriminators,
  following the SiennaSchemas spelling, with `COMPONENT_BASE` and `NATURAL_UNITS` arms.
- Every per-unit row records the base it resolves against; no silent defaults.
- All three point-to-point HVDC variants share `two_terminal_hvdc_lines`, discriminated
  by `converter_type`.
- Time-series associations mirror infrastore's catalog: `time_series_associations`,
  `feature_sets` and `timestamp_sets`, keyed by a store-minted association id.

### Unit registry

- `schema/unit_registry.sql` is generated from SiennaSchemas' `Core/units.json` plus
  the DB-owned `schema/column_conventions.json`, and sealed with a sha256 over a
  canonical byte representation. 41 quantity kinds, 66 allowed units, 405 column
  conventions, 9 basis rules.
- Anti-tamper triggers make the registry tables immutable outside the generator.
- Units vocabulary follows QUDT terminology: `quantity_kind`, never `quantity_type`.

### Known limitations

- Create-only. No migration path; `schema.sql` drops every table before creating them.
- 44 of 96 upstream components have a table. Dynamics, services/reserves and the
  investment policy layer have none.
- No PowerSystems `System` converter in either direction.
- Foreign keys are off unless the consumer sets `PRAGMA foreign_keys = ON` on each
  connection — SQLite does not persist it in the file.
- 14 of 52 tables are not `STRICT`, so declared numeric columns on those tables accept
  text.

[Unreleased]: https://github.com/Sienna-Platform/SiennaGridDB/compare/v0.6.0...HEAD
[0.6.0]: https://github.com/Sienna-Platform/SiennaGridDB/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Sienna-Platform/SiennaGridDB/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Sienna-Platform/SiennaGridDB/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Sienna-Platform/SiennaGridDB/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Sienna-Platform/SiennaGridDB/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Sienna-Platform/SiennaGridDB/releases/tag/v0.1.0
