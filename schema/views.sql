-- BEGIN GENERATED BRANCH VIEWS
-- Do not edit this region. scripts/generate_sql_schema.py writes it from the
-- SiennaSchemas components (schema/schema_map.json) and the per-table
-- dispositions (schema/sql_codegen_map.json). Edit those and regenerate.

-- The tables whose rows may be TransmissionInterface members.
CREATE VIEW IF NOT EXISTS interface_member_tables (name) AS
VALUES
    ('transmission_lines'),
    ('generic_arc_impedances'),
    ('transmission_interchanges'),
    ('discrete_controlled_ac_branches'),
    ('series_compensators'),
    ('two_winding_transformers'),
    ('three_winding_transformers'),
    ('two_terminal_hvdc_lines'),
    ('tmodel_hvdc_lines');

-- Every row of those tables, by id and name.
CREATE VIEW IF NOT EXISTS branch_names AS
    SELECT id, name FROM transmission_lines
    UNION ALL
    SELECT id, name FROM generic_arc_impedances
    UNION ALL
    SELECT id, name FROM transmission_interchanges
    UNION ALL
    SELECT id, name FROM discrete_controlled_ac_branches
    UNION ALL
    SELECT id, name FROM series_compensators
    UNION ALL
    SELECT id, name FROM two_winding_transformers
    UNION ALL
    SELECT id, name FROM three_winding_transformers
    UNION ALL
    SELECT id, name FROM two_terminal_hvdc_lines
    UNION ALL
    SELECT id, name FROM tmodel_hvdc_lines;

-- END GENERATED BRANCH VIEWS

CREATE VIEW IF NOT EXISTS column_units AS
SELECT
    uc.table_name,
    uc.column_name,
    uc.unit,
    uc.quantity_kind,
    qt.dimension,
    uc.discriminator_column,
    uc.discriminator_value,
    uc.description,
    uc.base_power_ref,
    uc.base_voltage_ref,
    ubr.base_expression
FROM
    unit_conventions uc
    JOIN quantity_kinds qt ON uc.quantity_kind = qt.name
    LEFT JOIN unit_basis_rules ubr ON uc.quantity_kind = ubr.quantity_kind
ORDER BY
    uc.table_name,
    uc.column_name;

-- Typed columns first: thermal and hydro generators keep their limits in columns,
-- and the cost tables keep operation_cost in a column. Other types use attributes.
CREATE VIEW IF NOT EXISTS operational_data AS
WITH typed (id, active_power_limits, time_limits, ramp_limits, operation_cost) AS (
    SELECT id, active_power_limits, time_limits, ramp_limits, operation_cost
    FROM thermal_generators
    UNION ALL
    SELECT id, active_power_limits, time_limits, ramp_limits, operation_cost
    FROM hydro_generators
    UNION ALL
    SELECT id, NULL, NULL, ramp_limits, operation_cost FROM storage_units
    UNION ALL
    SELECT id, NULL, NULL, NULL, operation_cost FROM renewable_generators
    UNION ALL
    SELECT id, NULL, NULL, NULL, operation_cost FROM sources
    UNION ALL
    SELECT id, NULL, NULL, NULL, operation_cost FROM virtual_participants
)
SELECT
    e.id AS entity_id,
    e.entity_table,
    e.entity_type,
    json_extract(coalesce(t.active_power_limits, apl.value), '$.min') AS active_power_limit_min,
    json_extract(mr.value, '$') AS must_run,
    json_extract(coalesce(t.time_limits, tl.value), '$.up') AS uptime,
    json_extract(coalesce(t.time_limits, tl.value), '$.down') AS downtime,
    json_extract(coalesce(t.ramp_limits, rl.value), '$.up') AS ramp_up,
    json_extract(coalesce(t.ramp_limits, rl.value), '$.down') AS ramp_down,
    coalesce(t.operation_cost, oc.value) AS operational_cost,
    json_type(coalesce(t.operation_cost, oc.value)) AS operational_cost_type
FROM
    entities e
    LEFT JOIN typed t ON t.id = e.id
    LEFT JOIN attributes apl ON e.id = apl.entity_id
    AND apl.name = 'active_power_limits'
    LEFT JOIN attributes mr ON e.id = mr.entity_id
    AND mr.name = 'must_run'
    LEFT JOIN attributes tl ON e.id = tl.entity_id
    AND tl.name = 'time_limits'
    LEFT JOIN attributes rl ON e.id = rl.entity_id
    AND rl.name = 'ramp_limits'
    LEFT JOIN attributes oc ON e.id = oc.entity_id
    AND oc.name = 'operation_cost'
WHERE
    -- Only include entities that have at least one operational value
    (
        t.id IS NOT NULL
        OR apl.entity_id IS NOT NULL
        OR mr.entity_id IS NOT NULL
        OR tl.entity_id IS NOT NULL
        OR rl.entity_id IS NOT NULL
        OR oc.entity_id IS NOT NULL
    );

-- Who contributes to each service, with the type of both sides.
CREATE VIEW IF NOT EXISTS service_contributors AS
SELECT
    sa.service_id,
    s.entity_type AS service_type,
    sa.entity_id,
    m.entity_type
FROM
    service_associations sa
    JOIN entities s ON s.id = sa.service_id
    JOIN entities m ON m.id = sa.entity_id;

-- Each direction_mapping entry resolved to a member branch: the keys are branch
-- names, matched against the names of the interface's service_associations members.
CREATE VIEW IF NOT EXISTS interface_branch_directions AS
SELECT
    ti.id AS interface_id,
    b.id AS branch_id,
    CAST(d.value AS INTEGER) AS direction,
    b.name AS branch_name
FROM
    transmission_interfaces ti
    JOIN json_each(ti.direction_mapping) d
    JOIN service_associations sa ON sa.service_id = ti.id
    JOIN branch_names b ON b.id = sa.entity_id
    AND b.name = d.key;

-- direction_mapping names that resolve to no member branch of their interface, or
-- to more than one: names are unique per table, not across branch tables. Empty for
-- valid data.
CREATE VIEW IF NOT EXISTS interface_direction_violations AS
SELECT
    ti.id AS interface_id,
    d.key AS branch_name
FROM
    transmission_interfaces ti
    JOIN json_each(ti.direction_mapping) d
WHERE
    NOT EXISTS (
        SELECT
            1
        FROM
            interface_branch_directions ibd
        WHERE
            ibd.interface_id = ti.id
            AND ibd.branch_name = d.key
    )
UNION
SELECT
    interface_id,
    branch_name
FROM
    interface_branch_directions
GROUP BY
    interface_id,
    branch_name
HAVING
    count(*) > 1;

-- (device, service) pairs a market bid offers into: its cost's
-- ancillary_service_offers ids. Reads every cost column that can hold a bid,
-- plus operation_cost attribute rows for types whose cost has no column.
CREATE VIEW IF NOT EXISTS service_bid_offers AS
WITH costs (device_id, cost) AS (
    SELECT id, operation_cost FROM thermal_generators
    UNION ALL
    SELECT id, operation_cost FROM renewable_generators
    UNION ALL
    SELECT id, operation_cost FROM hydro_generators
    UNION ALL
    SELECT id, operation_cost FROM storage_units
    UNION ALL
    SELECT id, operation_cost FROM sources
    UNION ALL
    SELECT id, operation_cost FROM virtual_participants
    UNION ALL
    SELECT id, spread_bid FROM point_to_point_bids
    UNION ALL
    SELECT entity_id, value FROM attributes WHERE name = 'operation_cost'
)
SELECT DISTINCT
    c.device_id,
    o.value AS service_id
FROM
    costs c
    JOIN json_each(c.cost, '$.ancillary_service_offers') o
WHERE
    o.type <> 'null';

-- The bid series behind each reserve offer. PSY names a device's bid series
-- after the reserve, so they are the device's associations with that name.
CREATE VIEW IF NOT EXISTS service_bids AS
SELECT
    o.device_id,
    o.service_id,
    ts.id AS association_id,
    ts.time_series_type
FROM
    service_bid_offers o
    JOIN reserves r ON r.id = o.service_id
    JOIN time_series_associations ts ON ts.owner_id = o.device_id
    AND ts.owner_category = 'Component'
    AND ts.name = r.name;

-- Offers into a service the device is not a member of; empty for valid data. A
-- view, not a trigger: device rows insert before memberships, so a row
-- trigger would fire too early.
CREATE VIEW IF NOT EXISTS service_offer_violations AS
SELECT
    o.device_id,
    o.service_id
FROM
    service_bid_offers o
WHERE
    NOT EXISTS (
        SELECT
            1
        FROM
            service_associations sa
        WHERE
            sa.service_id = o.service_id
            AND sa.entity_id = o.device_id
    );

-- Every time series reference in a stored payload (association_id,
-- *_association_id, energy_input_cost_time_series) no association resolves; empty after
-- a complete insert. test_dangling_view_covers_every_reference_column checks it.
CREATE VIEW IF NOT EXISTS dangling_time_series_references AS
WITH
    payloads (entity_id, source_table, source_column, payload) AS (
        SELECT entity_id, 'attributes', name, value FROM attributes
        UNION ALL
        SELECT id, 'hydro_generators', 'operation_cost', operation_cost FROM hydro_generators
        UNION ALL
        SELECT id, 'hydro_reservoirs', 'head_to_volume_factor', head_to_volume_factor
        FROM hydro_reservoirs
        UNION ALL
        SELECT id, 'hydro_reservoirs', 'operation_cost', operation_cost FROM hydro_reservoirs
        UNION ALL
        SELECT id, 'plants', 'value', value FROM plants
        UNION ALL
        SELECT id, 'point_to_point_bids', 'spread_bid', spread_bid FROM point_to_point_bids
        UNION ALL
        SELECT id, 'renewable_generators', 'operation_cost', operation_cost
        FROM renewable_generators
        UNION ALL
        SELECT id, 'reserves', 'variable', variable FROM reserves
        UNION ALL
        SELECT id, 'sources', 'operation_cost', operation_cost FROM sources
        UNION ALL
        SELECT id, 'storage_technologies', 'operation_costs', operation_costs
        FROM storage_technologies
        UNION ALL
        SELECT id, 'storage_technologies', 'capital_costs_charge', capital_costs_charge FROM storage_technologies
        UNION ALL
        SELECT id, 'storage_technologies', 'capital_costs_discharge', capital_costs_discharge FROM storage_technologies
        UNION ALL
        SELECT id, 'storage_technologies', 'capital_costs_energy', capital_costs_energy FROM storage_technologies
        UNION ALL
        SELECT id, 'storage_technologies', 'interconnection_cost', interconnection_cost FROM storage_technologies
        UNION ALL
        SELECT id, 'storage_units', 'operation_cost', operation_cost FROM storage_units
        UNION ALL
        SELECT id, 'supplemental_attributes', 'value', value FROM supplemental_attributes
        UNION ALL
        SELECT id, 'supply_technologies', 'capital_costs', capital_costs FROM supply_technologies
        UNION ALL
        SELECT id, 'supply_technologies', 'operation_costs', operation_costs
        FROM supply_technologies
        UNION ALL
        SELECT id, 'thermal_generators', 'operation_cost', operation_cost FROM thermal_generators
        UNION ALL
        SELECT id, 'transport_technologies', 'capital_costs', capital_costs
        FROM transport_technologies
        UNION ALL
        SELECT id, 'transport_technologies', 'line_loss', line_loss FROM transport_technologies
        UNION ALL
        SELECT id, 'virtual_participants', 'operation_cost', operation_cost
        FROM virtual_participants
    )
SELECT
    p.entity_id,
    p.source_table,
    p.source_column,
    t.fullkey AS path,
    t.value AS association_id
FROM
    payloads p,
    json_tree(p.payload) t
WHERE
    json_valid(p.payload)
    AND t.type IN ('integer', 'real')
    -- A bare integer payload has no key: its column (or attribute) names it.
    AND (
        coalesce(t.key, p.source_column) IN ('association_id', 'energy_input_cost_time_series')
        OR coalesce(t.key, p.source_column) GLOB '*_association_id'
    )
    AND NOT EXISTS (
        SELECT
            1
        FROM
            time_series_associations a
        WHERE
            a.id = t.value
    );
