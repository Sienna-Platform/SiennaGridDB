-- BEGIN GENERATED TABLE TRIGGERS
-- Do not edit this region. scripts/generate_sql_schema.py writes it from the
-- SiennaSchemas components (schema/schema_map.json) and the per-table
-- dispositions (schema/sql_codegen_map.json). Edit those and regenerate.

-- A row's id must already be in entities, under this table.

CREATE TRIGGER IF NOT EXISTS check_planning_regions_entity_exists BEFORE
INSERT
    ON planning_regions
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'planning_regions'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'planning_regions.id must exist in entities with entity_table planning_regions before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_arcs_entity_exists BEFORE
INSERT
    ON arcs
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'arcs'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs.id must exist in entities with entity_table arcs before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_thermal_generators_entity_exists BEFORE
INSERT
    ON thermal_generators
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'thermal_generators'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'thermal_generators.id must exist in entities with entity_table thermal_generators before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_renewable_generators_entity_exists BEFORE
INSERT
    ON renewable_generators
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'renewable_generators'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'renewable_generators.id must exist in entities with entity_table renewable_generators before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_generators_entity_exists BEFORE
INSERT
    ON hydro_generators
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'hydro_generators'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_generators.id must exist in entities with entity_table hydro_generators before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_storage_units_entity_exists BEFORE
INSERT
    ON storage_units
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'storage_units'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'storage_units.id must exist in entities with entity_table storage_units before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_entity_exists BEFORE
INSERT
    ON hydro_reservoirs
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'hydro_reservoirs'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs.id must exist in entities with entity_table hydro_reservoirs before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_loads_entity_exists BEFORE
INSERT
    ON loads
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'loads'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'loads.id must exist in entities with entity_table loads before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_lines_entity_exists BEFORE
INSERT
    ON transmission_lines
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'transmission_lines'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_lines.id must exist in entities with entity_table transmission_lines before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_generic_arc_impedances_entity_exists BEFORE
INSERT
    ON generic_arc_impedances
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'generic_arc_impedances'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'generic_arc_impedances.id must exist in entities with entity_table generic_arc_impedances before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_interchanges_entity_exists BEFORE
INSERT
    ON transmission_interchanges
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'transmission_interchanges'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_interchanges.id must exist in entities with entity_table transmission_interchanges before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_reserves_entity_exists BEFORE
INSERT
    ON reserves
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'reserves'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'reserves.id must exist in entities with entity_table reserves before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_interfaces_entity_exists BEFORE
INSERT
    ON transmission_interfaces
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'transmission_interfaces'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_interfaces.id must exist in entities with entity_table transmission_interfaces before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_discrete_controlled_ac_branches_entity_exists BEFORE
INSERT
    ON discrete_controlled_ac_branches
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'discrete_controlled_ac_branches'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'discrete_controlled_ac_branches.id must exist in entities with entity_table discrete_controlled_ac_branches before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_series_compensators_entity_exists BEFORE
INSERT
    ON series_compensators
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'series_compensators'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'series_compensators.id must exist in entities with entity_table series_compensators before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transformer_circuits_entity_exists BEFORE
INSERT
    ON transformer_circuits
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'transformer_circuits'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transformer_circuits.id must exist in entities with entity_table transformer_circuits before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_winding_transformers_entity_exists BEFORE
INSERT
    ON two_winding_transformers
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'two_winding_transformers'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_winding_transformers.id must exist in entities with entity_table two_winding_transformers before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_three_winding_transformers_entity_exists BEFORE
INSERT
    ON three_winding_transformers
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'three_winding_transformers'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'three_winding_transformers.id must exist in entities with entity_table three_winding_transformers before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_terminal_hvdc_lines_entity_exists BEFORE
INSERT
    ON two_terminal_hvdc_lines
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'two_terminal_hvdc_lines'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_terminal_hvdc_lines.id must exist in entities with entity_table two_terminal_hvdc_lines before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_tmodel_hvdc_lines_entity_exists BEFORE
INSERT
    ON tmodel_hvdc_lines
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'tmodel_hvdc_lines'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'tmodel_hvdc_lines.id must exist in entities with entity_table tmodel_hvdc_lines before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_synchronous_condensers_entity_exists BEFORE
INSERT
    ON synchronous_condensers
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'synchronous_condensers'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'synchronous_condensers.id must exist in entities with entity_table synchronous_condensers before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_fixed_admittance_entity_exists BEFORE
INSERT
    ON fixed_admittance
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'fixed_admittance'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'fixed_admittance.id must exist in entities with entity_table fixed_admittance before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_switched_admittance_entity_exists BEFORE
INSERT
    ON switched_admittance
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'switched_admittance'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'switched_admittance.id must exist in entities with entity_table switched_admittance before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_sources_entity_exists BEFORE
INSERT
    ON sources
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'sources'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'sources.id must exist in entities with entity_table sources before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_interconnecting_converters_entity_exists BEFORE
INSERT
    ON interconnecting_converters
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'interconnecting_converters'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'interconnecting_converters.id must exist in entities with entity_table interconnecting_converters before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_facts_control_devices_entity_exists BEFORE
INSERT
    ON facts_control_devices
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'facts_control_devices'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'facts_control_devices.id must exist in entities with entity_table facts_control_devices before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_balancing_topologies_entity_exists BEFORE
INSERT
    ON balancing_topologies
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'balancing_topologies'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'balancing_topologies.id must exist in entities with entity_table balancing_topologies before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_ac_buses_entity_exists BEFORE
INSERT
    ON ac_buses
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'ac_buses'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'ac_buses.id must exist in entities with entity_table ac_buses before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_dc_buses_entity_exists BEFORE
INSERT
    ON dc_buses
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'dc_buses'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'dc_buses.id must exist in entities with entity_table dc_buses before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_supply_technologies_entity_exists BEFORE
INSERT
    ON supply_technologies
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'supply_technologies'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supply_technologies.id must exist in entities with entity_table supply_technologies before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_storage_technologies_entity_exists BEFORE
INSERT
    ON storage_technologies
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'storage_technologies'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'storage_technologies.id must exist in entities with entity_table storage_technologies before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transport_technologies_entity_exists BEFORE
INSERT
    ON transport_technologies
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'transport_technologies'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transport_technologies.id must exist in entities with entity_table transport_technologies before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_demand_technologies_entity_exists BEFORE
INSERT
    ON demand_technologies
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'demand_technologies'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'demand_technologies.id must exist in entities with entity_table demand_technologies before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_trading_hubs_entity_exists BEFORE
INSERT
    ON trading_hubs
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'trading_hubs'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'trading_hubs.id must exist in entities with entity_table trading_hubs before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_virtual_participants_entity_exists BEFORE
INSERT
    ON virtual_participants
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'virtual_participants'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'virtual_participants.id must exist in entities with entity_table virtual_participants before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_point_to_point_bids_entity_exists BEFORE
INSERT
    ON point_to_point_bids
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'point_to_point_bids'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'point_to_point_bids.id must exist in entities with entity_table point_to_point_bids before insert'
    );

END;

-- A row's id is its entities row: changing it would move the row to another entity.

CREATE TRIGGER IF NOT EXISTS prevent_planning_regions_id_update BEFORE
UPDATE
    OF id ON planning_regions
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'planning_regions.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_arcs_id_update BEFORE
UPDATE
    OF id ON arcs
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_thermal_generators_id_update BEFORE
UPDATE
    OF id ON thermal_generators
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'thermal_generators.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_renewable_generators_id_update BEFORE
UPDATE
    OF id ON renewable_generators
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'renewable_generators.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_hydro_generators_id_update BEFORE
UPDATE
    OF id ON hydro_generators
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_generators.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_storage_units_id_update BEFORE
UPDATE
    OF id ON storage_units
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'storage_units.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_hydro_reservoirs_id_update BEFORE
UPDATE
    OF id ON hydro_reservoirs
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_loads_id_update BEFORE
UPDATE
    OF id ON loads
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'loads.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_transmission_lines_id_update BEFORE
UPDATE
    OF id ON transmission_lines
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_lines.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_generic_arc_impedances_id_update BEFORE
UPDATE
    OF id ON generic_arc_impedances
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'generic_arc_impedances.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_transmission_interchanges_id_update BEFORE
UPDATE
    OF id ON transmission_interchanges
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_interchanges.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_reserves_id_update BEFORE
UPDATE
    OF id ON reserves
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'reserves.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_transmission_interfaces_id_update BEFORE
UPDATE
    OF id ON transmission_interfaces
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_interfaces.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_discrete_controlled_ac_branches_id_update BEFORE
UPDATE
    OF id ON discrete_controlled_ac_branches
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'discrete_controlled_ac_branches.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_series_compensators_id_update BEFORE
UPDATE
    OF id ON series_compensators
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'series_compensators.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_transformer_circuits_id_update BEFORE
UPDATE
    OF id ON transformer_circuits
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'transformer_circuits.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_two_winding_transformers_id_update BEFORE
UPDATE
    OF id ON two_winding_transformers
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_winding_transformers.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_three_winding_transformers_id_update BEFORE
UPDATE
    OF id ON three_winding_transformers
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'three_winding_transformers.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_two_terminal_hvdc_lines_id_update BEFORE
UPDATE
    OF id ON two_terminal_hvdc_lines
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_terminal_hvdc_lines.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_tmodel_hvdc_lines_id_update BEFORE
UPDATE
    OF id ON tmodel_hvdc_lines
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'tmodel_hvdc_lines.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_synchronous_condensers_id_update BEFORE
UPDATE
    OF id ON synchronous_condensers
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'synchronous_condensers.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_fixed_admittance_id_update BEFORE
UPDATE
    OF id ON fixed_admittance
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'fixed_admittance.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_switched_admittance_id_update BEFORE
UPDATE
    OF id ON switched_admittance
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'switched_admittance.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_sources_id_update BEFORE
UPDATE
    OF id ON sources
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'sources.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_interconnecting_converters_id_update BEFORE
UPDATE
    OF id ON interconnecting_converters
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'interconnecting_converters.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_facts_control_devices_id_update BEFORE
UPDATE
    OF id ON facts_control_devices
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'facts_control_devices.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_balancing_topologies_id_update BEFORE
UPDATE
    OF id ON balancing_topologies
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'balancing_topologies.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_ac_buses_id_update BEFORE
UPDATE
    OF id ON ac_buses
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'ac_buses.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_dc_buses_id_update BEFORE
UPDATE
    OF id ON dc_buses
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'dc_buses.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_supply_technologies_id_update BEFORE
UPDATE
    OF id ON supply_technologies
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'supply_technologies.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_storage_technologies_id_update BEFORE
UPDATE
    OF id ON storage_technologies
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'storage_technologies.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_transport_technologies_id_update BEFORE
UPDATE
    OF id ON transport_technologies
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'transport_technologies.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_demand_technologies_id_update BEFORE
UPDATE
    OF id ON demand_technologies
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'demand_technologies.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_trading_hubs_id_update BEFORE
UPDATE
    OF id ON trading_hubs
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'trading_hubs.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_virtual_participants_id_update BEFORE
UPDATE
    OF id ON virtual_participants
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'virtual_participants.id cannot change; delete the row and insert it again'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_point_to_point_bids_id_update BEFORE
UPDATE
    OF id ON point_to_point_bids
    WHEN NEW.id IS NOT OLD.id
BEGIN
SELECT
    RAISE(
        ABORT,
        'point_to_point_bids.id cannot change; delete the row and insert it again'
    );

END;

-- Deleting a child row also deletes its entities row; entities has no cascading FK of its own.
CREATE TRIGGER IF NOT EXISTS delete_planning_regions_entity
AFTER
    DELETE ON planning_regions FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_arcs_entity
AFTER
    DELETE ON arcs FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_thermal_generators_entity
AFTER
    DELETE ON thermal_generators FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_renewable_generators_entity
AFTER
    DELETE ON renewable_generators FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_hydro_generators_entity
AFTER
    DELETE ON hydro_generators FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_storage_units_entity
AFTER
    DELETE ON storage_units FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_hydro_reservoirs_entity
AFTER
    DELETE ON hydro_reservoirs FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_loads_entity
AFTER
    DELETE ON loads FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_transmission_lines_entity
AFTER
    DELETE ON transmission_lines FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_generic_arc_impedances_entity
AFTER
    DELETE ON generic_arc_impedances FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_transmission_interchanges_entity
AFTER
    DELETE ON transmission_interchanges FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_reserves_entity
AFTER
    DELETE ON reserves FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_transmission_interfaces_entity
AFTER
    DELETE ON transmission_interfaces FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_discrete_controlled_ac_branches_entity
AFTER
    DELETE ON discrete_controlled_ac_branches FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_series_compensators_entity
AFTER
    DELETE ON series_compensators FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_transformer_circuits_entity
AFTER
    DELETE ON transformer_circuits FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_two_winding_transformers_entity
AFTER
    DELETE ON two_winding_transformers FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_three_winding_transformers_entity
AFTER
    DELETE ON three_winding_transformers FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_two_terminal_hvdc_lines_entity
AFTER
    DELETE ON two_terminal_hvdc_lines FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_tmodel_hvdc_lines_entity
AFTER
    DELETE ON tmodel_hvdc_lines FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_synchronous_condensers_entity
AFTER
    DELETE ON synchronous_condensers FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_fixed_admittance_entity
AFTER
    DELETE ON fixed_admittance FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_switched_admittance_entity
AFTER
    DELETE ON switched_admittance FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_sources_entity
AFTER
    DELETE ON sources FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_interconnecting_converters_entity
AFTER
    DELETE ON interconnecting_converters FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_facts_control_devices_entity
AFTER
    DELETE ON facts_control_devices FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_balancing_topologies_entity
AFTER
    DELETE ON balancing_topologies FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_ac_buses_entity
AFTER
    DELETE ON ac_buses FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_dc_buses_entity
AFTER
    DELETE ON dc_buses FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_supply_technologies_entity
AFTER
    DELETE ON supply_technologies FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_storage_technologies_entity
AFTER
    DELETE ON storage_technologies FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_transport_technologies_entity
AFTER
    DELETE ON transport_technologies FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_demand_technologies_entity
AFTER
    DELETE ON demand_technologies FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_trading_hubs_entity
AFTER
    DELETE ON trading_hubs FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_virtual_participants_entity
AFTER
    DELETE ON virtual_participants FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_point_to_point_bids_entity
AFTER
    DELETE ON point_to_point_bids FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

-- A name belongs to one row. These triggers fire before the UNIQUE index, so
-- INSERT OR REPLACE cannot delete the other row without its delete triggers.

CREATE TRIGGER IF NOT EXISTS check_planning_regions_name_owner_insert BEFORE
INSERT
    ON planning_regions
    WHEN EXISTS (
        SELECT
            1
        FROM
            planning_regions
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: planning_regions.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_planning_regions_name_owner_update BEFORE
UPDATE
    OF name ON planning_regions
    WHEN EXISTS (
        SELECT
            1
        FROM
            planning_regions
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: planning_regions.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_thermal_generators_name_owner_insert BEFORE
INSERT
    ON thermal_generators
    WHEN EXISTS (
        SELECT
            1
        FROM
            thermal_generators
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: thermal_generators.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_thermal_generators_name_owner_update BEFORE
UPDATE
    OF name ON thermal_generators
    WHEN EXISTS (
        SELECT
            1
        FROM
            thermal_generators
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: thermal_generators.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_renewable_generators_name_owner_insert BEFORE
INSERT
    ON renewable_generators
    WHEN EXISTS (
        SELECT
            1
        FROM
            renewable_generators
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: renewable_generators.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_renewable_generators_name_owner_update BEFORE
UPDATE
    OF name ON renewable_generators
    WHEN EXISTS (
        SELECT
            1
        FROM
            renewable_generators
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: renewable_generators.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_generators_name_owner_insert BEFORE
INSERT
    ON hydro_generators
    WHEN EXISTS (
        SELECT
            1
        FROM
            hydro_generators
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: hydro_generators.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_generators_name_owner_update BEFORE
UPDATE
    OF name ON hydro_generators
    WHEN EXISTS (
        SELECT
            1
        FROM
            hydro_generators
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: hydro_generators.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_storage_units_name_owner_insert BEFORE
INSERT
    ON storage_units
    WHEN EXISTS (
        SELECT
            1
        FROM
            storage_units
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: storage_units.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_storage_units_name_owner_update BEFORE
UPDATE
    OF name ON storage_units
    WHEN EXISTS (
        SELECT
            1
        FROM
            storage_units
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: storage_units.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_name_owner_insert BEFORE
INSERT
    ON hydro_reservoirs
    WHEN EXISTS (
        SELECT
            1
        FROM
            hydro_reservoirs
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: hydro_reservoirs.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_name_owner_update BEFORE
UPDATE
    OF name ON hydro_reservoirs
    WHEN EXISTS (
        SELECT
            1
        FROM
            hydro_reservoirs
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: hydro_reservoirs.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_loads_name_owner_insert BEFORE
INSERT
    ON loads
    WHEN EXISTS (
        SELECT
            1
        FROM
            loads
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: loads.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_loads_name_owner_update BEFORE
UPDATE
    OF name ON loads
    WHEN EXISTS (
        SELECT
            1
        FROM
            loads
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: loads.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_lines_name_owner_insert BEFORE
INSERT
    ON transmission_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            transmission_lines
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: transmission_lines.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_lines_name_owner_update BEFORE
UPDATE
    OF name ON transmission_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            transmission_lines
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: transmission_lines.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_generic_arc_impedances_name_owner_insert BEFORE
INSERT
    ON generic_arc_impedances
    WHEN EXISTS (
        SELECT
            1
        FROM
            generic_arc_impedances
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: generic_arc_impedances.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_generic_arc_impedances_name_owner_update BEFORE
UPDATE
    OF name ON generic_arc_impedances
    WHEN EXISTS (
        SELECT
            1
        FROM
            generic_arc_impedances
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: generic_arc_impedances.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_interchanges_name_owner_insert BEFORE
INSERT
    ON transmission_interchanges
    WHEN EXISTS (
        SELECT
            1
        FROM
            transmission_interchanges
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: transmission_interchanges.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_interchanges_name_owner_update BEFORE
UPDATE
    OF name ON transmission_interchanges
    WHEN EXISTS (
        SELECT
            1
        FROM
            transmission_interchanges
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: transmission_interchanges.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_reserves_name_owner_insert BEFORE
INSERT
    ON reserves
    WHEN EXISTS (
        SELECT
            1
        FROM
            reserves
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: reserves.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_reserves_name_owner_update BEFORE
UPDATE
    OF name ON reserves
    WHEN EXISTS (
        SELECT
            1
        FROM
            reserves
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: reserves.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_interfaces_name_owner_insert BEFORE
INSERT
    ON transmission_interfaces
    WHEN EXISTS (
        SELECT
            1
        FROM
            transmission_interfaces
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: transmission_interfaces.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transmission_interfaces_name_owner_update BEFORE
UPDATE
    OF name ON transmission_interfaces
    WHEN EXISTS (
        SELECT
            1
        FROM
            transmission_interfaces
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: transmission_interfaces.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_discrete_controlled_ac_branches_name_owner_insert BEFORE
INSERT
    ON discrete_controlled_ac_branches
    WHEN EXISTS (
        SELECT
            1
        FROM
            discrete_controlled_ac_branches
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: discrete_controlled_ac_branches.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_discrete_controlled_ac_branches_name_owner_update BEFORE
UPDATE
    OF name ON discrete_controlled_ac_branches
    WHEN EXISTS (
        SELECT
            1
        FROM
            discrete_controlled_ac_branches
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: discrete_controlled_ac_branches.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_series_compensators_name_owner_insert BEFORE
INSERT
    ON series_compensators
    WHEN EXISTS (
        SELECT
            1
        FROM
            series_compensators
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: series_compensators.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_series_compensators_name_owner_update BEFORE
UPDATE
    OF name ON series_compensators
    WHEN EXISTS (
        SELECT
            1
        FROM
            series_compensators
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: series_compensators.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_winding_transformers_name_owner_insert BEFORE
INSERT
    ON two_winding_transformers
    WHEN EXISTS (
        SELECT
            1
        FROM
            two_winding_transformers
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: two_winding_transformers.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_winding_transformers_name_owner_update BEFORE
UPDATE
    OF name ON two_winding_transformers
    WHEN EXISTS (
        SELECT
            1
        FROM
            two_winding_transformers
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: two_winding_transformers.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_three_winding_transformers_name_owner_insert BEFORE
INSERT
    ON three_winding_transformers
    WHEN EXISTS (
        SELECT
            1
        FROM
            three_winding_transformers
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: three_winding_transformers.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_three_winding_transformers_name_owner_update BEFORE
UPDATE
    OF name ON three_winding_transformers
    WHEN EXISTS (
        SELECT
            1
        FROM
            three_winding_transformers
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: three_winding_transformers.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_terminal_hvdc_lines_name_owner_insert BEFORE
INSERT
    ON two_terminal_hvdc_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            two_terminal_hvdc_lines
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: two_terminal_hvdc_lines.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_terminal_hvdc_lines_name_owner_update BEFORE
UPDATE
    OF name ON two_terminal_hvdc_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            two_terminal_hvdc_lines
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: two_terminal_hvdc_lines.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_tmodel_hvdc_lines_name_owner_insert BEFORE
INSERT
    ON tmodel_hvdc_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            tmodel_hvdc_lines
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: tmodel_hvdc_lines.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_tmodel_hvdc_lines_name_owner_update BEFORE
UPDATE
    OF name ON tmodel_hvdc_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            tmodel_hvdc_lines
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: tmodel_hvdc_lines.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_synchronous_condensers_name_owner_insert BEFORE
INSERT
    ON synchronous_condensers
    WHEN EXISTS (
        SELECT
            1
        FROM
            synchronous_condensers
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: synchronous_condensers.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_synchronous_condensers_name_owner_update BEFORE
UPDATE
    OF name ON synchronous_condensers
    WHEN EXISTS (
        SELECT
            1
        FROM
            synchronous_condensers
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: synchronous_condensers.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_fixed_admittance_name_owner_insert BEFORE
INSERT
    ON fixed_admittance
    WHEN EXISTS (
        SELECT
            1
        FROM
            fixed_admittance
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: fixed_admittance.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_fixed_admittance_name_owner_update BEFORE
UPDATE
    OF name ON fixed_admittance
    WHEN EXISTS (
        SELECT
            1
        FROM
            fixed_admittance
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: fixed_admittance.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_switched_admittance_name_owner_insert BEFORE
INSERT
    ON switched_admittance
    WHEN EXISTS (
        SELECT
            1
        FROM
            switched_admittance
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: switched_admittance.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_switched_admittance_name_owner_update BEFORE
UPDATE
    OF name ON switched_admittance
    WHEN EXISTS (
        SELECT
            1
        FROM
            switched_admittance
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: switched_admittance.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_sources_name_owner_insert BEFORE
INSERT
    ON sources
    WHEN EXISTS (
        SELECT
            1
        FROM
            sources
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: sources.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_sources_name_owner_update BEFORE
UPDATE
    OF name ON sources
    WHEN EXISTS (
        SELECT
            1
        FROM
            sources
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: sources.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_interconnecting_converters_name_owner_insert BEFORE
INSERT
    ON interconnecting_converters
    WHEN EXISTS (
        SELECT
            1
        FROM
            interconnecting_converters
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: interconnecting_converters.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_interconnecting_converters_name_owner_update BEFORE
UPDATE
    OF name ON interconnecting_converters
    WHEN EXISTS (
        SELECT
            1
        FROM
            interconnecting_converters
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: interconnecting_converters.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_facts_control_devices_name_owner_insert BEFORE
INSERT
    ON facts_control_devices
    WHEN EXISTS (
        SELECT
            1
        FROM
            facts_control_devices
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: facts_control_devices.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_facts_control_devices_name_owner_update BEFORE
UPDATE
    OF name ON facts_control_devices
    WHEN EXISTS (
        SELECT
            1
        FROM
            facts_control_devices
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: facts_control_devices.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_balancing_topologies_name_owner_insert BEFORE
INSERT
    ON balancing_topologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            balancing_topologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: balancing_topologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_balancing_topologies_name_owner_update BEFORE
UPDATE
    OF name ON balancing_topologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            balancing_topologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: balancing_topologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_ac_buses_name_owner_insert BEFORE
INSERT
    ON ac_buses
    WHEN EXISTS (
        SELECT
            1
        FROM
            ac_buses
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: ac_buses.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_ac_buses_name_owner_update BEFORE
UPDATE
    OF name ON ac_buses
    WHEN EXISTS (
        SELECT
            1
        FROM
            ac_buses
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: ac_buses.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_dc_buses_name_owner_insert BEFORE
INSERT
    ON dc_buses
    WHEN EXISTS (
        SELECT
            1
        FROM
            dc_buses
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: dc_buses.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_dc_buses_name_owner_update BEFORE
UPDATE
    OF name ON dc_buses
    WHEN EXISTS (
        SELECT
            1
        FROM
            dc_buses
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: dc_buses.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_supply_technologies_name_owner_insert BEFORE
INSERT
    ON supply_technologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            supply_technologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: supply_technologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_supply_technologies_name_owner_update BEFORE
UPDATE
    OF name ON supply_technologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            supply_technologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: supply_technologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_storage_technologies_name_owner_insert BEFORE
INSERT
    ON storage_technologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            storage_technologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: storage_technologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_storage_technologies_name_owner_update BEFORE
UPDATE
    OF name ON storage_technologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            storage_technologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: storage_technologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transport_technologies_name_owner_insert BEFORE
INSERT
    ON transport_technologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            transport_technologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: transport_technologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_transport_technologies_name_owner_update BEFORE
UPDATE
    OF name ON transport_technologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            transport_technologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: transport_technologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_demand_technologies_name_owner_insert BEFORE
INSERT
    ON demand_technologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            demand_technologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: demand_technologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_demand_technologies_name_owner_update BEFORE
UPDATE
    OF name ON demand_technologies
    WHEN EXISTS (
        SELECT
            1
        FROM
            demand_technologies
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: demand_technologies.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_trading_hubs_name_owner_insert BEFORE
INSERT
    ON trading_hubs
    WHEN EXISTS (
        SELECT
            1
        FROM
            trading_hubs
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: trading_hubs.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_trading_hubs_name_owner_update BEFORE
UPDATE
    OF name ON trading_hubs
    WHEN EXISTS (
        SELECT
            1
        FROM
            trading_hubs
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: trading_hubs.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_virtual_participants_name_owner_insert BEFORE
INSERT
    ON virtual_participants
    WHEN EXISTS (
        SELECT
            1
        FROM
            virtual_participants
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: virtual_participants.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_virtual_participants_name_owner_update BEFORE
UPDATE
    OF name ON virtual_participants
    WHEN EXISTS (
        SELECT
            1
        FROM
            virtual_participants
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: virtual_participants.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_point_to_point_bids_name_owner_insert BEFORE
INSERT
    ON point_to_point_bids
    WHEN EXISTS (
        SELECT
            1
        FROM
            point_to_point_bids
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: point_to_point_bids.name is used by another row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_point_to_point_bids_name_owner_update BEFORE
UPDATE
    OF name ON point_to_point_bids
    WHEN EXISTS (
        SELECT
            1
        FROM
            point_to_point_bids
        WHERE
            name = NEW.name
            AND id IS NOT NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'UNIQUE constraint failed: point_to_point_bids.name is used by another row'
    );

END;

-- An arc_domain table's arc must connect topologies of that domain (entity_types.is_dc),
-- on an insert or update of the branch and on an update of the arc's endpoints.
-- A foreign key can't express this, since arcs reference entities generically
-- and the domain lives on entity_types.
CREATE TRIGGER IF NOT EXISTS enforce_transmission_lines_arc_domain_insert BEFORE
INSERT
    ON transmission_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_lines.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_transmission_lines_arc_domain_update BEFORE
UPDATE
    OF arc_id ON transmission_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_lines.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_transmission_lines_arc_domain_endpoints BEFORE
UPDATE
    OF from_id, to_id ON arcs
    WHEN EXISTS (
        SELECT
            1
        FROM
            transmission_lines t,
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            t.arc_id = NEW.id
            AND e.id IN (NEW.from_id, NEW.to_id)
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs row is the transmission_lines.arc_id of a branch, so its endpoints must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_generic_arc_impedances_arc_domain_insert BEFORE
INSERT
    ON generic_arc_impedances
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'generic_arc_impedances.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_generic_arc_impedances_arc_domain_update BEFORE
UPDATE
    OF arc_id ON generic_arc_impedances
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'generic_arc_impedances.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_generic_arc_impedances_arc_domain_endpoints BEFORE
UPDATE
    OF from_id, to_id ON arcs
    WHEN EXISTS (
        SELECT
            1
        FROM
            generic_arc_impedances t,
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            t.arc_id = NEW.id
            AND e.id IN (NEW.from_id, NEW.to_id)
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs row is the generic_arc_impedances.arc_id of a branch, so its endpoints must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_discrete_controlled_ac_branches_arc_domain_insert BEFORE
INSERT
    ON discrete_controlled_ac_branches
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'discrete_controlled_ac_branches.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_discrete_controlled_ac_branches_arc_domain_update BEFORE
UPDATE
    OF arc_id ON discrete_controlled_ac_branches
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'discrete_controlled_ac_branches.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_discrete_controlled_ac_branches_arc_domain_endpoints BEFORE
UPDATE
    OF from_id, to_id ON arcs
    WHEN EXISTS (
        SELECT
            1
        FROM
            discrete_controlled_ac_branches t,
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            t.arc_id = NEW.id
            AND e.id IN (NEW.from_id, NEW.to_id)
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs row is the discrete_controlled_ac_branches.arc_id of a branch, so its endpoints must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_series_compensators_arc_domain_insert BEFORE
INSERT
    ON series_compensators
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'series_compensators.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_series_compensators_arc_domain_update BEFORE
UPDATE
    OF arc_id ON series_compensators
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'series_compensators.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_series_compensators_arc_domain_endpoints BEFORE
UPDATE
    OF from_id, to_id ON arcs
    WHEN EXISTS (
        SELECT
            1
        FROM
            series_compensators t,
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            t.arc_id = NEW.id
            AND e.id IN (NEW.from_id, NEW.to_id)
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs row is the series_compensators.arc_id of a branch, so its endpoints must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_transformer_circuits_arc_domain_insert BEFORE
INSERT
    ON transformer_circuits
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transformer_circuits.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_transformer_circuits_arc_domain_update BEFORE
UPDATE
    OF arc_id ON transformer_circuits
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transformer_circuits.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_transformer_circuits_arc_domain_endpoints BEFORE
UPDATE
    OF from_id, to_id ON arcs
    WHEN EXISTS (
        SELECT
            1
        FROM
            transformer_circuits t,
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            t.arc_id = NEW.id
            AND e.id IN (NEW.from_id, NEW.to_id)
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs row is the transformer_circuits.arc_id of a branch, so its endpoints must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_two_terminal_hvdc_lines_arc_domain_insert BEFORE
INSERT
    ON two_terminal_hvdc_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_terminal_hvdc_lines.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_two_terminal_hvdc_lines_arc_domain_update BEFORE
UPDATE
    OF arc_id ON two_terminal_hvdc_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_terminal_hvdc_lines.arc_id must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_two_terminal_hvdc_lines_arc_domain_endpoints BEFORE
UPDATE
    OF from_id, to_id ON arcs
    WHEN EXISTS (
        SELECT
            1
        FROM
            two_terminal_hvdc_lines t,
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            t.arc_id = NEW.id
            AND e.id IN (NEW.from_id, NEW.to_id)
            AND et.is_dc <> 0
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs row is the two_terminal_hvdc_lines.arc_id of a branch, so its endpoints must connect AC topologies (entity_types.is_dc = 0); use tmodel_hvdc_lines for DC-network branches'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_tmodel_hvdc_lines_arc_domain_insert BEFORE
INSERT
    ON tmodel_hvdc_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 1
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'tmodel_hvdc_lines.arc_id must connect DC buses (entity_types.is_dc = 1); use two_terminal_hvdc_lines for point-to-point HVDC instead.'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_tmodel_hvdc_lines_arc_domain_update BEFORE
UPDATE
    OF arc_id ON tmodel_hvdc_lines
    WHEN EXISTS (
        SELECT
            1
        FROM
            arcs a
            JOIN entities e ON e.id IN (a.from_id, a.to_id)
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            a.id = NEW.arc_id
            AND et.is_dc <> 1
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'tmodel_hvdc_lines.arc_id must connect DC buses (entity_types.is_dc = 1); use two_terminal_hvdc_lines for point-to-point HVDC instead.'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_tmodel_hvdc_lines_arc_domain_endpoints BEFORE
UPDATE
    OF from_id, to_id ON arcs
    WHEN EXISTS (
        SELECT
            1
        FROM
            tmodel_hvdc_lines t,
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            t.arc_id = NEW.id
            AND e.id IN (NEW.from_id, NEW.to_id)
            AND et.is_dc <> 1
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'arcs row is the tmodel_hvdc_lines.arc_id of a branch, so its endpoints must connect DC buses (entity_types.is_dc = 1); use two_terminal_hvdc_lines for point-to-point HVDC instead.'
    );

END;

-- An attribute_references id array lists only rows of its target table, and a
-- listed row cannot be deleted. The array lives in attributes, where a foreign
-- key cannot reach it.
CREATE TRIGGER IF NOT EXISTS restrict_loads_delete_planning_regions_out_of_area_load_ids BEFORE
DELETE ON loads
    WHEN EXISTS (
        SELECT
            1
        FROM
            attributes a,
            json_each(a.value) j
        WHERE
            a.TYPE IN ('Area')
            AND lower(a.name) = 'out_of_area_load_ids'
            AND j.value = OLD.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'loads row is listed in planning_regions.out_of_area_load_ids; remove it from the list first'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_planning_regions_out_of_area_load_ids_targets_insert BEFORE
INSERT
    ON attributes
    WHEN NEW.TYPE IN ('Area')
    AND lower(NEW.name) = 'out_of_area_load_ids'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'loads'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'planning_regions.out_of_area_load_ids lists an id that is not a loads row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_planning_regions_out_of_area_load_ids_targets_update BEFORE
UPDATE
    OF TYPE, name, value ON attributes
    WHEN NEW.TYPE IN ('Area')
    AND lower(NEW.name) = 'out_of_area_load_ids'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'loads'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'planning_regions.out_of_area_load_ids lists an id that is not a loads row'
    );

END;

CREATE TRIGGER IF NOT EXISTS restrict_hydro_generators_delete_hydro_reservoirs_upstream_turbines BEFORE
DELETE ON hydro_generators
    WHEN EXISTS (
        SELECT
            1
        FROM
            attributes a,
            json_each(a.value) j
        WHERE
            a.TYPE IN ('HydroReservoir')
            AND lower(a.name) = 'upstream_turbines'
            AND j.value = OLD.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_generators row is listed in hydro_reservoirs.upstream_turbines; remove it from the list first'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_upstream_turbines_targets_insert BEFORE
INSERT
    ON attributes
    WHEN NEW.TYPE IN ('HydroReservoir')
    AND lower(NEW.name) = 'upstream_turbines'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'hydro_generators'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs.upstream_turbines lists an id that is not a hydro_generators row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_upstream_turbines_targets_update BEFORE
UPDATE
    OF TYPE, name, value ON attributes
    WHEN NEW.TYPE IN ('HydroReservoir')
    AND lower(NEW.name) = 'upstream_turbines'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'hydro_generators'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs.upstream_turbines lists an id that is not a hydro_generators row'
    );

END;

CREATE TRIGGER IF NOT EXISTS restrict_hydro_generators_delete_hydro_reservoirs_downstream_turbines BEFORE
DELETE ON hydro_generators
    WHEN EXISTS (
        SELECT
            1
        FROM
            attributes a,
            json_each(a.value) j
        WHERE
            a.TYPE IN ('HydroReservoir')
            AND lower(a.name) = 'downstream_turbines'
            AND j.value = OLD.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_generators row is listed in hydro_reservoirs.downstream_turbines; remove it from the list first'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_downstream_turbines_targets_insert BEFORE
INSERT
    ON attributes
    WHEN NEW.TYPE IN ('HydroReservoir')
    AND lower(NEW.name) = 'downstream_turbines'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'hydro_generators'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs.downstream_turbines lists an id that is not a hydro_generators row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_downstream_turbines_targets_update BEFORE
UPDATE
    OF TYPE, name, value ON attributes
    WHEN NEW.TYPE IN ('HydroReservoir')
    AND lower(NEW.name) = 'downstream_turbines'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'hydro_generators'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs.downstream_turbines lists an id that is not a hydro_generators row'
    );

END;

CREATE TRIGGER IF NOT EXISTS restrict_hydro_reservoirs_delete_hydro_reservoirs_upstream_reservoirs BEFORE
DELETE ON hydro_reservoirs
    WHEN EXISTS (
        SELECT
            1
        FROM
            attributes a,
            json_each(a.value) j
        WHERE
            a.TYPE IN ('HydroReservoir')
            AND lower(a.name) = 'upstream_reservoirs'
            AND j.value = OLD.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs row is listed in hydro_reservoirs.upstream_reservoirs; remove it from the list first'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_upstream_reservoirs_targets_insert BEFORE
INSERT
    ON attributes
    WHEN NEW.TYPE IN ('HydroReservoir')
    AND lower(NEW.name) = 'upstream_reservoirs'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'hydro_reservoirs'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs.upstream_reservoirs lists an id that is not a hydro_reservoirs row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_hydro_reservoirs_upstream_reservoirs_targets_update BEFORE
UPDATE
    OF TYPE, name, value ON attributes
    WHEN NEW.TYPE IN ('HydroReservoir')
    AND lower(NEW.name) = 'upstream_reservoirs'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'hydro_reservoirs'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoirs.upstream_reservoirs lists an id that is not a hydro_reservoirs row'
    );

END;

CREATE TRIGGER IF NOT EXISTS restrict_ac_buses_delete_two_terminal_hvdc_lines_remote_regulated_bus_from BEFORE
DELETE ON ac_buses
    WHEN EXISTS (
        SELECT
            1
        FROM
            attributes a,
            json_each(a.value) j
        WHERE
            a.TYPE IN ('TwoTerminalGenericHVDCLine', 'TwoTerminalLCCLine', 'TwoTerminalVSCLine')
            AND lower(a.name) = 'remote_regulated_bus_from'
            AND j.value = OLD.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'ac_buses row is listed in two_terminal_hvdc_lines.remote_regulated_bus_from; remove it from the list first'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_terminal_hvdc_lines_remote_regulated_bus_from_targets_insert BEFORE
INSERT
    ON attributes
    WHEN NEW.TYPE IN ('TwoTerminalGenericHVDCLine', 'TwoTerminalLCCLine', 'TwoTerminalVSCLine')
    AND lower(NEW.name) = 'remote_regulated_bus_from'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'ac_buses'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_terminal_hvdc_lines.remote_regulated_bus_from lists an id that is not a ac_buses row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_terminal_hvdc_lines_remote_regulated_bus_from_targets_update BEFORE
UPDATE
    OF TYPE, name, value ON attributes
    WHEN NEW.TYPE IN ('TwoTerminalGenericHVDCLine', 'TwoTerminalLCCLine', 'TwoTerminalVSCLine')
    AND lower(NEW.name) = 'remote_regulated_bus_from'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'ac_buses'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_terminal_hvdc_lines.remote_regulated_bus_from lists an id that is not a ac_buses row'
    );

END;

CREATE TRIGGER IF NOT EXISTS restrict_ac_buses_delete_two_terminal_hvdc_lines_remote_regulated_bus_to BEFORE
DELETE ON ac_buses
    WHEN EXISTS (
        SELECT
            1
        FROM
            attributes a,
            json_each(a.value) j
        WHERE
            a.TYPE IN ('TwoTerminalGenericHVDCLine', 'TwoTerminalLCCLine', 'TwoTerminalVSCLine')
            AND lower(a.name) = 'remote_regulated_bus_to'
            AND j.value = OLD.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'ac_buses row is listed in two_terminal_hvdc_lines.remote_regulated_bus_to; remove it from the list first'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_terminal_hvdc_lines_remote_regulated_bus_to_targets_insert BEFORE
INSERT
    ON attributes
    WHEN NEW.TYPE IN ('TwoTerminalGenericHVDCLine', 'TwoTerminalLCCLine', 'TwoTerminalVSCLine')
    AND lower(NEW.name) = 'remote_regulated_bus_to'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'ac_buses'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_terminal_hvdc_lines.remote_regulated_bus_to lists an id that is not a ac_buses row'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_two_terminal_hvdc_lines_remote_regulated_bus_to_targets_update BEFORE
UPDATE
    OF TYPE, name, value ON attributes
    WHEN NEW.TYPE IN ('TwoTerminalGenericHVDCLine', 'TwoTerminalLCCLine', 'TwoTerminalVSCLine')
    AND lower(NEW.name) = 'remote_regulated_bus_to'
    AND EXISTS (
        SELECT
            1
        FROM
            json_each(NEW.value) j
        WHERE
            NOT EXISTS (
                SELECT
                    1
                FROM
                    entities e
                WHERE
                    e.id = j.value
                    AND e.entity_table = 'ac_buses'
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'two_terminal_hvdc_lines.remote_regulated_bus_to lists an id that is not a ac_buses row'
    );

END;

-- END GENERATED TABLE TRIGGERS

CREATE TRIGGER IF NOT EXISTS check_supplemental_attributes_entity_exists BEFORE
INSERT
    ON supplemental_attributes
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.id
            AND entity_table = 'supplemental_attributes'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attributes.id must exist in entities with entity_table supplemental_attributes before insert'
    );

END;

CREATE TRIGGER IF NOT EXISTS check_plants_entity_exists BEFORE
INSERT ON plants
    WHEN NOT EXISTS (
        SELECT 1
        FROM entities
        WHERE id = NEW.id
            AND entity_table = 'plants'
    ) BEGIN
SELECT RAISE(
        ABORT,
        'plants.id must exist in entities with entity_table plants before insert'
    );
END;


-- An entity's table and type are fixed once inserted: the triggers keyed on them
-- check a row only when that row is written, so a later change would bypass them.
CREATE TRIGGER IF NOT EXISTS enforce_entities_identity_update BEFORE
UPDATE
    OF entity_table,
    entity_type ON entities
    WHEN NEW.entity_table IS NOT OLD.entity_table
    OR NEW.entity_type IS NOT OLD.entity_type
BEGIN
SELECT
    RAISE(
        ABORT,
        'entities.entity_table and entities.entity_type cannot change after insert.'
    );

END;

-- Business Logic Validation Triggers
CREATE TRIGGER enforce_arc_entity_types_insert
AFTER
INSERT
    ON arcs
BEGIN
SELECT
    CASE
        WHEN NOT EXISTS (
            SELECT
                1
            FROM
                entities
            WHERE
                id = NEW.from_id
        ) THEN RAISE(ABORT, 'arcs.from_id must reference an existing entity')
        WHEN NOT EXISTS (
            SELECT
                1
            FROM
                entities
            WHERE
                id = NEW.to_id
        ) THEN RAISE(ABORT, 'arcs.to_id must reference an existing entity')
        WHEN (
            SELECT
                et.is_topology
            FROM
                entities e
                JOIN entity_types et ON e.entity_type = et.name
            WHERE
                e.id = NEW.from_id
        ) = 0 THEN RAISE(
            ABORT,
            'arcs.from_id must reference a topology entity (entity_types.is_topology = 1)'
        )
        WHEN (
            SELECT
                et.is_topology
            FROM
                entities e
                JOIN entity_types et ON e.entity_type = et.name
            WHERE
                e.id = NEW.to_id
        ) = 0 THEN RAISE(
            ABORT,
            'arcs.to_id must reference a topology entity (entity_types.is_topology = 1)'
        )
    END;

END;

CREATE TRIGGER enforce_arc_entity_types_update
AFTER
UPDATE
    OF from_id,
    to_id ON arcs
BEGIN
SELECT
    CASE
        WHEN NOT EXISTS (
            SELECT
                1
            FROM
                entities
            WHERE
                id = NEW.from_id
        ) THEN RAISE(ABORT, 'arcs.from_id must reference an existing entity')
        WHEN NOT EXISTS (
            SELECT
                1
            FROM
                entities
            WHERE
                id = NEW.to_id
        ) THEN RAISE(ABORT, 'arcs.to_id must reference an existing entity')
        WHEN (
            SELECT
                et.is_topology
            FROM
                entities e
                JOIN entity_types et ON e.entity_type = et.name
            WHERE
                e.id = NEW.from_id
        ) = 0 THEN RAISE(
            ABORT,
            'arcs.from_id must reference a topology entity (entity_types.is_topology = 1)'
        )
        WHEN (
            SELECT
                et.is_topology
            FROM
                entities e
                JOIN entity_types et ON e.entity_type = et.name
            WHERE
                e.id = NEW.to_id
        ) = 0 THEN RAISE(
            ABORT,
            'arcs.to_id must reference a topology entity (entity_types.is_topology = 1)'
        )
    END;

END;

-- A turbine (hydro_generators or storage_units) may draw from at most one upstream reservoir.
CREATE TRIGGER IF NOT EXISTS enforce_turbine_single_upstream_reservoir BEFORE
INSERT
    ON hydro_reservoir_connections
    WHEN (
        SELECT
            entity_table
        FROM
            entities
        WHERE
            id = NEW.sink_id
    ) IN ('hydro_generators', 'storage_units')
    AND (
        SELECT
            entity_table
        FROM
            entities
        WHERE
            id = NEW.source_id
    ) = 'hydro_reservoirs'
BEGIN
SELECT
    CASE
        WHEN EXISTS (
            SELECT
                1
            FROM
                hydro_reservoir_connections hrc
                JOIN entities e_source ON hrc.source_id = e_source.id
            WHERE
                hrc.sink_id = NEW.sink_id
                AND e_source.entity_table = 'hydro_reservoirs'
        ) THEN RAISE(
            ABORT,
            'A turbine may have at most one upstream reservoir.'
        )
    END;

END;

CREATE TRIGGER IF NOT EXISTS enforce_turbine_single_upstream_reservoir_update BEFORE
UPDATE
    OF source_id,
    sink_id ON hydro_reservoir_connections
    WHEN (
        SELECT
            entity_table
        FROM
            entities
        WHERE
            id = NEW.sink_id
    ) IN ('hydro_generators', 'storage_units')
    AND (
        SELECT
            entity_table
        FROM
            entities
        WHERE
            id = NEW.source_id
    ) = 'hydro_reservoirs'
BEGIN
SELECT
    CASE
        WHEN EXISTS (
            SELECT
                1
            FROM
                hydro_reservoir_connections hrc
                JOIN entities e_source ON hrc.source_id = e_source.id
            WHERE
                hrc.sink_id = NEW.sink_id
                AND e_source.entity_table = 'hydro_reservoirs'
                AND hrc.rowid != OLD.rowid
        ) THEN RAISE(
            ABORT,
            'A turbine may have at most one upstream reservoir.'
        )
    END;

END;

-- A turbine (hydro_generators or storage_units) may feed at most one downstream reservoir.
CREATE TRIGGER IF NOT EXISTS enforce_turbine_single_downstream_reservoir BEFORE
INSERT
    ON hydro_reservoir_connections
    WHEN (
        SELECT
            entity_table
        FROM
            entities
        WHERE
            id = NEW.source_id
    ) IN ('hydro_generators', 'storage_units')
    AND (
        SELECT
            entity_table
        FROM
            entities
        WHERE
            id = NEW.sink_id
    ) = 'hydro_reservoirs'
BEGIN
SELECT
    CASE
        WHEN EXISTS (
            SELECT
                1
            FROM
                hydro_reservoir_connections hrc
                JOIN entities e_sink ON hrc.sink_id = e_sink.id
            WHERE
                hrc.source_id = NEW.source_id
                AND e_sink.entity_table = 'hydro_reservoirs'
        ) THEN RAISE(
            ABORT,
            'A turbine may have at most one downstream reservoir.'
        )
    END;

END;

CREATE TRIGGER IF NOT EXISTS enforce_turbine_single_downstream_reservoir_update BEFORE
UPDATE
    OF source_id,
    sink_id ON hydro_reservoir_connections
    WHEN (
        SELECT
            entity_table
        FROM
            entities
        WHERE
            id = NEW.source_id
    ) IN ('hydro_generators', 'storage_units')
    AND (
        SELECT
            entity_table
        FROM
            entities
        WHERE
            id = NEW.sink_id
    ) = 'hydro_reservoirs'
BEGIN
SELECT
    CASE
        WHEN EXISTS (
            SELECT
                1
            FROM
                hydro_reservoir_connections hrc
                JOIN entities e_sink ON hrc.sink_id = e_sink.id
            WHERE
                hrc.source_id = NEW.source_id
                AND e_sink.entity_table = 'hydro_reservoirs'
                AND hrc.rowid != OLD.rowid
        ) THEN RAISE(
            ABORT,
            'A turbine may have at most one downstream reservoir.'
        )
    END;

END;

-- Both ends of a hydro connection are hydro components: a reservoir, a turbine
-- (hydro_generators) or a pumped-storage unit (storage_units).
CREATE TRIGGER IF NOT EXISTS enforce_hydro_reservoir_connections_domain BEFORE
INSERT
    ON hydro_reservoir_connections
    WHEN (
        SELECT
            count(*)
        FROM
            entities
        WHERE
            id IN (NEW.source_id, NEW.sink_id)
            AND entity_table IN ('hydro_reservoirs', 'hydro_generators', 'storage_units')
    ) < 2
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoir_connections must connect hydro_reservoirs, hydro_generators or storage_units rows'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_hydro_reservoir_connections_domain_update BEFORE
UPDATE
    OF source_id,
    sink_id ON hydro_reservoir_connections
    WHEN (
        SELECT
            count(*)
        FROM
            entities
        WHERE
            id IN (NEW.source_id, NEW.sink_id)
            AND entity_table IN ('hydro_reservoirs', 'hydro_generators', 'storage_units')
    ) < 2
BEGIN
SELECT
    RAISE(
        ABORT,
        'hydro_reservoir_connections must connect hydro_reservoirs, hydro_generators or storage_units rows'
    );

END;

-- Deleting a child row also deletes its entities row; entities has no cascading FK of its own.
CREATE TRIGGER IF NOT EXISTS delete_supplemental_attributes_entity
AFTER
    DELETE ON supplemental_attributes FOR EACH ROW
BEGIN
DELETE FROM
    entities
WHERE
    id = OLD.id;

END;

CREATE TRIGGER IF NOT EXISTS delete_plants_entity
AFTER DELETE ON plants
FOR EACH ROW
BEGIN
    DELETE FROM entities WHERE id = OLD.id;
END;

-- =============================================================================
-- Unit Registry Immutability Triggers
-- UPDATE and DELETE are always blocked; INSERT is blocked once the registry is
-- sealed (a checksum row exists).
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS prevent_unit_management_metadata_update BEFORE
UPDATE
    ON unit_management_metadata
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_management_metadata is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_unit_management_metadata_delete BEFORE DELETE ON unit_management_metadata
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_management_metadata is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_unit_management_metadata_insert BEFORE
INSERT
    ON unit_management_metadata
    WHEN EXISTS (
        SELECT
            1
        FROM
            unit_management_metadata
        WHERE
            KEY = 'unit_conventions_checksum'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_management_metadata is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_quantity_kinds_update BEFORE
UPDATE
    ON quantity_kinds
BEGIN
SELECT
    RAISE(
        ABORT,
        'quantity_kinds is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_quantity_kinds_delete BEFORE DELETE ON quantity_kinds
BEGIN
SELECT
    RAISE(
        ABORT,
        'quantity_kinds is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_quantity_kinds_insert BEFORE
INSERT
    ON quantity_kinds
    WHEN EXISTS (
        SELECT
            1
        FROM
            unit_management_metadata
        WHERE
            KEY = 'unit_conventions_checksum'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'quantity_kinds is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_unit_conventions_update BEFORE
UPDATE
    ON unit_conventions
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_conventions is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_unit_conventions_delete BEFORE DELETE ON unit_conventions
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_conventions is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_unit_conventions_insert BEFORE
INSERT
    ON unit_conventions
    WHEN EXISTS (
        SELECT
            1
        FROM
            unit_management_metadata
        WHERE
            KEY = 'unit_conventions_checksum'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_conventions is immutable outside scripts/generate_unit_registry.py.'
    );

END;

-- allowed_units is the registry vocabulary table, sealed the same way.
CREATE TRIGGER IF NOT EXISTS prevent_allowed_units_update BEFORE
UPDATE
    ON allowed_units
BEGIN
SELECT
    RAISE(
        ABORT,
        'allowed_units is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_allowed_units_delete BEFORE DELETE ON allowed_units
BEGIN
SELECT
    RAISE(
        ABORT,
        'allowed_units is immutable outside scripts/generate_unit_registry.py.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_allowed_units_insert BEFORE
INSERT
    ON allowed_units
    WHEN EXISTS (
        SELECT
            1
        FROM
            unit_management_metadata
        WHERE
            KEY = 'unit_conventions_checksum'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'allowed_units is immutable outside scripts/generate_unit_registry.py.'
    );

END;

-- unit_basis_rules (registry-linked): UPDATE and DELETE are blocked
-- unconditionally; INSERT is blocked only after the registry is sealed.
CREATE TRIGGER IF NOT EXISTS prevent_unit_basis_rules_update BEFORE
UPDATE
    ON unit_basis_rules
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_basis_rules is protected against ad-hoc edits. Regenerate the registry via scripts/generate_unit_registry.py and rebuild the database.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_unit_basis_rules_delete BEFORE DELETE ON unit_basis_rules
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_basis_rules is protected against ad-hoc edits. Regenerate the registry via scripts/generate_unit_registry.py and rebuild the database.'
    );

END;

CREATE TRIGGER IF NOT EXISTS prevent_unit_basis_rules_insert BEFORE
INSERT
    ON unit_basis_rules
    WHEN EXISTS (
        SELECT
            1
        FROM
            unit_management_metadata
        WHERE
            KEY = 'unit_conventions_checksum'
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'unit_basis_rules is protected against ad-hoc edits. Regenerate the registry via scripts/generate_unit_registry.py and rebuild the database.'
    );

END;

-- =============================================================================
-- Time Series Association Unit Validation Triggers (registry-linked)
-- quantity_kind is deliberately free-form (mirroring infrastore's catalog):
-- composite economic quantities ($/MWh, MMBtu/MWh) must not require a schema
-- migration. But a row that uses a REGISTERED quantity-type name must pair it
-- with a registered unit -- a typo'd or contradictory unit on a known quantity
-- is a defect, not a new vocabulary. A COMPONENT_BASE series is per-unit, so
-- quantity_kind alone says what it measures and units may be omitted.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS validate_time_series_associations_units_insert BEFORE
INSERT
    ON time_series_associations
    WHEN NEW.quantity_kind IS NOT NULL
    AND EXISTS (
        SELECT
            1
        FROM
            quantity_kinds
        WHERE
            name = NEW.quantity_kind
    )
    AND (
        (
            NEW.units IS NULL
            AND NEW.unit_system IS NOT 'component_base'
        )
        OR (
            NEW.units IS NOT NULL
            AND NOT EXISTS (
                SELECT
                    1
                FROM
                    allowed_units au
                WHERE
                    au.quantity_kind = NEW.quantity_kind
                    AND au.unit = NEW.units
            )
        )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'time_series_associations rows using a registered quantity_kind must carry a units value matching a registered (quantity_kind, unit) pair in allowed_units.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_time_series_associations_units_update BEFORE
UPDATE
    ON time_series_associations
    WHEN NEW.quantity_kind IS NOT NULL
    AND EXISTS (
        SELECT
            1
        FROM
            quantity_kinds
        WHERE
            name = NEW.quantity_kind
    )
    AND (
        (
            NEW.units IS NULL
            AND NEW.unit_system IS NOT 'component_base'
        )
        OR (
            NEW.units IS NOT NULL
            AND NOT EXISTS (
                SELECT
                    1
                FROM
                    allowed_units au
                WHERE
                    au.quantity_kind = NEW.quantity_kind
                    AND au.unit = NEW.units
            )
        )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'time_series_associations rows using a registered quantity_kind must carry a units value matching a registered (quantity_kind, unit) pair in allowed_units.'
    );

END;

-- =============================================================================
-- Reserve Shape Triggers
-- One reserves table holds three types; these mirror each type's required list
-- in the schemas, keyed on entities.entity_type.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS enforce_reserves_type_shape_insert BEFORE
INSERT
    ON reserves
BEGIN
SELECT
    CASE
        WHEN t.entity_type NOT IN ('OnlineReserve', 'OfflineReserve', 'GroupReserve') THEN RAISE(
            ABORT,
            'reserves rows must be OnlineReserve, OfflineReserve or GroupReserve entities.'
        )
        WHEN t.entity_type <> 'GroupReserve'
        AND NEW.time_frame IS NULL THEN RAISE(
            ABORT,
            'OnlineReserve and OfflineReserve rows require time_frame.'
        )
        WHEN t.entity_type = 'GroupReserve'
        AND (
            NEW.time_frame IS NOT NULL
            OR NEW.sustained_time IS NOT NULL
            OR NEW.max_output_fraction IS NOT NULL
            OR NEW.max_participation_factor IS NOT NULL
            OR NEW.deployed_fraction IS NOT NULL
        ) THEN RAISE(
            ABORT,
            'GroupReserve rows have no time_frame, sustained_time or participation fractions.'
        )
        WHEN t.entity_type = 'OfflineReserve'
        AND NEW.reserve_direction IS NOT NULL THEN RAISE(
            ABORT,
            'OfflineReserve rows have no reserve_direction: they are upward only.'
        )
        WHEN t.entity_type <> 'OfflineReserve'
        AND NEW.reserve_direction IS NULL THEN RAISE(
            ABORT,
            'OnlineReserve and GroupReserve rows require reserve_direction.'
        )
    END
FROM
    (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.id
    ) t;

END;

CREATE TRIGGER IF NOT EXISTS enforce_reserves_type_shape_update BEFORE
UPDATE
    ON reserves
BEGIN
SELECT
    CASE
        WHEN t.entity_type NOT IN ('OnlineReserve', 'OfflineReserve', 'GroupReserve') THEN RAISE(
            ABORT,
            'reserves rows must be OnlineReserve, OfflineReserve or GroupReserve entities.'
        )
        WHEN t.entity_type <> 'GroupReserve'
        AND NEW.time_frame IS NULL THEN RAISE(
            ABORT,
            'OnlineReserve and OfflineReserve rows require time_frame.'
        )
        WHEN t.entity_type = 'GroupReserve'
        AND (
            NEW.time_frame IS NOT NULL
            OR NEW.sustained_time IS NOT NULL
            OR NEW.max_output_fraction IS NOT NULL
            OR NEW.max_participation_factor IS NOT NULL
            OR NEW.deployed_fraction IS NOT NULL
        ) THEN RAISE(
            ABORT,
            'GroupReserve rows have no time_frame, sustained_time or participation fractions.'
        )
        WHEN t.entity_type = 'OfflineReserve'
        AND NEW.reserve_direction IS NOT NULL THEN RAISE(
            ABORT,
            'OfflineReserve rows have no reserve_direction: they are upward only.'
        )
        WHEN t.entity_type <> 'OfflineReserve'
        AND NEW.reserve_direction IS NULL THEN RAISE(
            ABORT,
            'OnlineReserve and GroupReserve rows require reserve_direction.'
        )
    END
FROM
    (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.id
    ) t;

END;

-- =============================================================================
-- Interface Direction Triggers
-- Each direction_mapping value must be 1 or -1; an integral real such as 1.0
-- counts, as in the SDKs' int encoder. Malformed JSON is left to the CHECK.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS enforce_transmission_interfaces_direction_insert BEFORE
INSERT
    ON transmission_interfaces
    WHEN EXISTS (
        SELECT
            1
        FROM
            json_each(
                CASE
                    WHEN NOT json_valid(NEW.direction_mapping) THEN NULL
                    WHEN json_type(NEW.direction_mapping) = 'object' THEN NEW.direction_mapping
                END
            )
        WHERE
            type NOT IN ('integer', 'real')
            OR value NOT IN (1, -1)
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_interfaces.direction_mapping values must be 1 or -1.'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_transmission_interfaces_direction_update BEFORE
UPDATE
    OF direction_mapping ON transmission_interfaces
    WHEN EXISTS (
        SELECT
            1
        FROM
            json_each(
                CASE
                    WHEN NOT json_valid(NEW.direction_mapping) THEN NULL
                    WHEN json_type(NEW.direction_mapping) = 'object' THEN NEW.direction_mapping
                END
            )
        WHERE
            type NOT IN ('integer', 'real')
            OR value NOT IN (1, -1)
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'transmission_interfaces.direction_mapping values must be 1 or -1.'
    );

END;

-- =============================================================================
-- Service Association Domain Triggers
-- service_id must be a service row, and each member must fit its kind: branches
-- for an interface, reserves for a group, static-injection devices for a reserve.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS enforce_service_associations_domain_insert BEFORE
INSERT
    ON service_associations
BEGIN
SELECT
    RAISE(
        ABORT,
        'service_associations.service_id must exist in reserves or transmission_interfaces.'
    )
WHERE
    NOT EXISTS (
        SELECT
            1
        FROM
            reserves
        WHERE
            id = NEW.service_id
    )
    AND NOT EXISTS (
        SELECT
            1
        FROM
            transmission_interfaces
        WHERE
            id = NEW.service_id
    );

SELECT
    CASE
        WHEN s.entity_type = 'GroupReserve'
        AND m.entity_table <> 'reserves' THEN RAISE(
            ABORT,
            'A GroupReserve''s members must be reserves.'
        )
        WHEN s.entity_table = 'transmission_interfaces'
        AND m.entity_table NOT IN (
                SELECT
                    name
                FROM
                    interface_member_tables
            ) THEN RAISE(
            ABORT,
            'A TransmissionInterface''s members must be branches.'
        )
        WHEN s.entity_type IN ('OnlineReserve', 'OfflineReserve')
        AND m.entity_table NOT IN (
                'thermal_generators',
                'renewable_generators',
                'hydro_generators',
                'storage_units',
                'loads',
                'sources',
                'synchronous_condensers',
                'fixed_admittance',
                'switched_admittance',
                'facts_control_devices',
                'interconnecting_converters'
            ) THEN RAISE(
            ABORT,
            'An OnlineReserve''s or OfflineReserve''s members must be devices, not services or branches.'
        )
    END
FROM
    entities s,
    entities m
WHERE
    s.id = NEW.service_id
    AND m.id = NEW.entity_id;

END;

CREATE TRIGGER IF NOT EXISTS enforce_service_associations_domain_update BEFORE
UPDATE
    OF service_id,
    entity_id ON service_associations
BEGIN
SELECT
    RAISE(
        ABORT,
        'service_associations.service_id must exist in reserves or transmission_interfaces.'
    )
WHERE
    NOT EXISTS (
        SELECT
            1
        FROM
            reserves
        WHERE
            id = NEW.service_id
    )
    AND NOT EXISTS (
        SELECT
            1
        FROM
            transmission_interfaces
        WHERE
            id = NEW.service_id
    );

SELECT
    CASE
        WHEN s.entity_type = 'GroupReserve'
        AND m.entity_table <> 'reserves' THEN RAISE(
            ABORT,
            'A GroupReserve''s members must be reserves.'
        )
        WHEN s.entity_table = 'transmission_interfaces'
        AND m.entity_table NOT IN (
                SELECT
                    name
                FROM
                    interface_member_tables
            ) THEN RAISE(
            ABORT,
            'A TransmissionInterface''s members must be branches.'
        )
        WHEN s.entity_type IN ('OnlineReserve', 'OfflineReserve')
        AND m.entity_table NOT IN (
                'thermal_generators',
                'renewable_generators',
                'hydro_generators',
                'storage_units',
                'loads',
                'sources',
                'synchronous_condensers',
                'fixed_admittance',
                'switched_admittance',
                'facts_control_devices',
                'interconnecting_converters'
            ) THEN RAISE(
            ABORT,
            'An OnlineReserve''s or OfflineReserve''s members must be devices, not services or branches.'
        )
    END
FROM
    entities s,
    entities m
WHERE
    s.id = NEW.service_id
    AND m.id = NEW.entity_id;

END;

-- =============================================================================
-- Supplemental Attribute Association Domain Triggers
-- attribute_id references entities, since plant-type attributes live in plants
-- rather than supplemental_attributes; these keep it to one of the two.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attribute_associations_attribute_domain BEFORE
INSERT
    ON supplemental_attribute_associations
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            supplemental_attributes
        WHERE
            id = NEW.attribute_id
    )
    AND NOT EXISTS (
        SELECT
            1
        FROM
            plants
        WHERE
            id = NEW.attribute_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attribute_associations.attribute_id must exist in supplemental_attributes or plants.'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attribute_associations_attribute_domain_update BEFORE
UPDATE
    OF attribute_id ON supplemental_attribute_associations
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            supplemental_attributes
        WHERE
            id = NEW.attribute_id
    )
    AND NOT EXISTS (
        SELECT
            1
        FROM
            plants
        WHERE
            id = NEW.attribute_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attribute_associations.attribute_id must exist in supplemental_attributes or plants.'
    );

END;

-- =============================================================================
-- Time Series Association Owner-Domain Triggers
-- owner_id references entities (both categories share the entities id-space
-- here, unlike infrastore's independent streams), but a 'SupplementalAttribute'
-- owner must actually be a supplemental attribute: a supplemental_attributes row,
-- or a plants row, where plant-type attributes live.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS enforce_time_series_associations_owner_domain BEFORE
INSERT
    ON time_series_associations
    WHEN NEW.owner_category = 'SupplementalAttribute'
    AND NOT EXISTS (
        SELECT
            1
        FROM
            supplemental_attributes
        WHERE
            id = NEW.owner_id
    )
    AND NOT EXISTS (
        SELECT
            1
        FROM
            plants
        WHERE
            id = NEW.owner_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'time_series_associations.owner_id must exist in supplemental_attributes or plants when owner_category = ''SupplementalAttribute''.'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_time_series_associations_owner_domain_update BEFORE
UPDATE
    OF owner_id,
    owner_category ON time_series_associations
    WHEN NEW.owner_category = 'SupplementalAttribute'
    AND NOT EXISTS (
        SELECT
            1
        FROM
            supplemental_attributes
        WHERE
            id = NEW.owner_id
    )
    AND NOT EXISTS (
        SELECT
            1
        FROM
            plants
        WHERE
            id = NEW.owner_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'time_series_associations.owner_id must exist in supplemental_attributes or plants when owner_category = ''SupplementalAttribute''.'
    );

END;

-- owner_type names the owner's entities.entity_type, and a 'Component' owner is
-- not a supplemental attribute or plant.
CREATE TRIGGER IF NOT EXISTS enforce_time_series_associations_owner_label BEFORE
INSERT
    ON time_series_associations
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.owner_id
            AND entity_type = NEW.owner_type
            AND (
                NEW.owner_category <> 'Component'
                OR entity_table NOT IN ('supplemental_attributes', 'plants')
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'time_series_associations.owner_type must be the owner''s entity_type, and a Component owner cannot be a supplemental attribute.'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_time_series_associations_owner_label_update BEFORE
UPDATE
    OF owner_id,
    owner_type,
    owner_category ON time_series_associations
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entities
        WHERE
            id = NEW.owner_id
            AND entity_type = NEW.owner_type
            AND (
                NEW.owner_category <> 'Component'
                OR entity_table NOT IN ('supplemental_attributes', 'plants')
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'time_series_associations.owner_type must be the owner''s entity_type, and a Component owner cannot be a supplemental attribute.'
    );

END;

-- =============================================================================
-- Attribute Unit Validation Triggers
-- A known attribute name must use its registered unit and quantity_kind from
-- unit_conventions. An unknown attribute with a numeric or structured value
-- needs a vocabulary-valid pair from allowed_units, unless attribute_identifiers
-- lists it as a non-physical identifier. Boolean, text, and null values are exempt.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS validate_attribute_unit_insert BEFORE
INSERT
    ON attributes
BEGIN
SELECT
    CASE
        -- Polymorphic attribute names have multiple registered rows; matching any one is enough.
        WHEN EXISTS (
            SELECT
                1
            FROM
                unit_conventions
            WHERE
                table_name = 'attributes'
                AND LOWER(column_name) = LOWER(NEW.name)
        )
        AND (
            NEW.unit IS NULL
            OR NEW.quantity_kind IS NULL
            OR NOT EXISTS (
                SELECT
                    1
                FROM
                    unit_conventions uc
                WHERE
                    uc.table_name = 'attributes'
                    AND LOWER(uc.column_name) = LOWER(NEW.name)
                    AND uc.unit = NEW.unit
                    AND uc.quantity_kind = NEW.quantity_kind
            )
        ) THEN RAISE(
            ABORT,
            'attributes.name is a known name and must use its registered unit and quantity_kind.'
        )
        -- A numeric identifier (e.g. a bus number) isn't a physical quantity;
        -- attribute_identifiers exempts it from needing a unit.
        WHEN NOT EXISTS (
            SELECT
                1
            FROM
                unit_conventions
            WHERE
                table_name = 'attributes'
                AND LOWER(column_name) = LOWER(NEW.name)
        )
        AND NOT EXISTS (
            SELECT
                1
            FROM
                attribute_identifiers ai
            WHERE
                LOWER(ai.TYPE) = LOWER(NEW.TYPE)
                AND LOWER(ai.name) = LOWER(NEW.name)
        )
        AND json_type(NEW.value) NOT IN ('true', 'false', 'null', 'text')
        AND (
            NEW.unit IS NULL
            OR NEW.quantity_kind IS NULL
            OR NOT EXISTS (
                SELECT
                    1
                FROM
                    allowed_units au
                WHERE
                    au.quantity_kind = NEW.quantity_kind
                    AND au.unit = NEW.unit
            )
        ) THEN RAISE(
            ABORT,
            'attributes.value, when numeric or structured, needs a vocabulary-valid unit and quantity_kind from allowed_units (use unit=1, quantity_kind=Dimensionless when none applies).'
        )
        -- An exempt identifier does not have to carry a unit, but if it carries
        -- one anyway the pair is still held to the vocabulary: exemption relieves
        -- the requirement, it does not license an unregistered unit.
        WHEN NOT EXISTS (
            SELECT
                1
            FROM
                unit_conventions
            WHERE
                table_name = 'attributes'
                AND LOWER(column_name) = LOWER(NEW.name)
        )
        AND EXISTS (
            SELECT
                1
            FROM
                attribute_identifiers ai
            WHERE
                LOWER(ai.TYPE) = LOWER(NEW.TYPE)
                AND LOWER(ai.name) = LOWER(NEW.name)
        )
        AND (
            NEW.unit IS NOT NULL
            OR NEW.quantity_kind IS NOT NULL
        )
        AND (
            NEW.unit IS NULL
            OR NEW.quantity_kind IS NULL
            OR NOT EXISTS (
                SELECT
                    1
                FROM
                    allowed_units au
                WHERE
                    au.quantity_kind = NEW.quantity_kind
                    AND au.unit = NEW.unit
            )
        ) THEN RAISE(
            ABORT,
            'attributes.name is an exempt identifier, so a unit is optional -- but a supplied unit and quantity_kind must still be a registered allowed_units pair.'
        )
    END;

END;

CREATE TRIGGER IF NOT EXISTS validate_attribute_unit_update BEFORE
UPDATE
    ON attributes
BEGIN
SELECT
    CASE
        -- Polymorphic attribute names have multiple registered rows; matching any one is enough.
        WHEN EXISTS (
            SELECT
                1
            FROM
                unit_conventions
            WHERE
                table_name = 'attributes'
                AND LOWER(column_name) = LOWER(NEW.name)
        )
        AND (
            NEW.unit IS NULL
            OR NEW.quantity_kind IS NULL
            OR NOT EXISTS (
                SELECT
                    1
                FROM
                    unit_conventions uc
                WHERE
                    uc.table_name = 'attributes'
                    AND LOWER(uc.column_name) = LOWER(NEW.name)
                    AND uc.unit = NEW.unit
                    AND uc.quantity_kind = NEW.quantity_kind
            )
        ) THEN RAISE(
            ABORT,
            'attributes.name is a known name and must use its registered unit and quantity_kind.'
        )
        -- A numeric identifier (e.g. a bus number) isn't a physical quantity;
        -- attribute_identifiers exempts it from needing a unit.
        WHEN NOT EXISTS (
            SELECT
                1
            FROM
                unit_conventions
            WHERE
                table_name = 'attributes'
                AND LOWER(column_name) = LOWER(NEW.name)
        )
        AND NOT EXISTS (
            SELECT
                1
            FROM
                attribute_identifiers ai
            WHERE
                LOWER(ai.TYPE) = LOWER(NEW.TYPE)
                AND LOWER(ai.name) = LOWER(NEW.name)
        )
        AND json_type(NEW.value) NOT IN ('true', 'false', 'null', 'text')
        AND (
            NEW.unit IS NULL
            OR NEW.quantity_kind IS NULL
            OR NOT EXISTS (
                SELECT
                    1
                FROM
                    allowed_units au
                WHERE
                    au.quantity_kind = NEW.quantity_kind
                    AND au.unit = NEW.unit
            )
        ) THEN RAISE(
            ABORT,
            'attributes.value, when numeric or structured, needs a vocabulary-valid unit and quantity_kind from allowed_units (use unit=1, quantity_kind=Dimensionless when none applies).'
        )
        -- An exempt identifier does not have to carry a unit, but if it carries
        -- one anyway the pair is still held to the vocabulary: exemption relieves
        -- the requirement, it does not license an unregistered unit.
        WHEN NOT EXISTS (
            SELECT
                1
            FROM
                unit_conventions
            WHERE
                table_name = 'attributes'
                AND LOWER(column_name) = LOWER(NEW.name)
        )
        AND EXISTS (
            SELECT
                1
            FROM
                attribute_identifiers ai
            WHERE
                LOWER(ai.TYPE) = LOWER(NEW.TYPE)
                AND LOWER(ai.name) = LOWER(NEW.name)
        )
        AND (
            NEW.unit IS NOT NULL
            OR NEW.quantity_kind IS NOT NULL
        )
        AND (
            NEW.unit IS NULL
            OR NEW.quantity_kind IS NULL
            OR NOT EXISTS (
                SELECT
                    1
                FROM
                    allowed_units au
                WHERE
                    au.quantity_kind = NEW.quantity_kind
                    AND au.unit = NEW.unit
            )
        ) THEN RAISE(
            ABORT,
            'attributes.name is an exempt identifier, so a unit is optional -- but a supplied unit and quantity_kind must still be a registered allowed_units pair.'
        )
    END;

END;

-- =============================================================================
-- Cost Payload Power-Units Guard
-- column_conventions.json registers cost curves in natural units only, with no
-- power_units discriminator, so only NATURAL_UNITS passes; a NULL or absent
-- power_units passes too, since the payload may be a plain curve. Keep this
-- trigger set in sync with column_conventions.json's production_cost /
-- operation_cost* rows.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS validate_thermal_generators_cost_units_insert BEFORE
INSERT
    ON thermal_generators
    WHEN json_extract(NEW.production_cost, '$.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_thermal_generators_cost_units_update BEFORE
UPDATE
    ON thermal_generators
    WHEN json_extract(NEW.production_cost, '$.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_renewable_generators_cost_units_insert BEFORE
INSERT
    ON renewable_generators
    WHEN json_extract(NEW.production_cost, '$.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_cost, '$.curtailment_cost.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_renewable_generators_cost_units_update BEFORE
UPDATE
    ON renewable_generators
    WHEN json_extract(NEW.production_cost, '$.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_cost, '$.curtailment_cost.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_hydro_generators_cost_units_insert BEFORE
INSERT
    ON hydro_generators
    WHEN json_extract(NEW.production_cost, '$.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_hydro_generators_cost_units_update BEFORE
UPDATE
    ON hydro_generators
    WHEN json_extract(NEW.production_cost, '$.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_storage_units_cost_units_insert BEFORE
INSERT
    ON storage_units
    WHEN json_extract(NEW.operation_cost, '$.charge_variable_cost.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_cost, '$.discharge_variable_cost.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_storage_units_cost_units_update BEFORE
UPDATE
    ON storage_units
    WHEN json_extract(NEW.operation_cost, '$.charge_variable_cost.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_cost, '$.discharge_variable_cost.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_hydro_reservoirs_cost_units_insert BEFORE
INSERT
    ON hydro_reservoirs
    WHEN json_extract(NEW.operation_cost, '$.variable.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_hydro_reservoirs_cost_units_update BEFORE
UPDATE
    ON hydro_reservoirs
    WHEN json_extract(NEW.operation_cost, '$.variable.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_supply_technologies_cost_units_insert BEFORE
INSERT
    ON supply_technologies
    WHEN json_extract(NEW.operation_costs, '$.variable.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_supply_technologies_cost_units_update BEFORE
UPDATE
    ON supply_technologies
    WHEN json_extract(NEW.operation_costs, '$.variable.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_storage_technologies_cost_units_insert BEFORE
INSERT
    ON storage_technologies
    WHEN json_extract(NEW.operation_costs, '$.charge_variable_cost.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_costs, '$.discharge_variable_cost.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_storage_technologies_cost_units_update BEFORE
UPDATE
    ON storage_technologies
    WHEN json_extract(NEW.operation_costs, '$.charge_variable_cost.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_costs, '$.discharge_variable_cost.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

-- sources' ImportExportCost payload guards import_offer_curves and
-- export_offer_curves, not a `variable` curve.
CREATE TRIGGER IF NOT EXISTS validate_sources_cost_units_insert BEFORE
INSERT
    ON sources
    WHEN json_extract(NEW.operation_cost, '$.import_offer_curves.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_cost, '$.export_offer_curves.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_sources_cost_units_update BEFORE
UPDATE
    ON sources
    WHEN json_extract(NEW.operation_cost, '$.import_offer_curves.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_cost, '$.export_offer_curves.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

-- virtual_participants' MarketBidCost payload guards incremental_offer_curves
-- and decremental_offer_curves, mirroring the sources guard above.
CREATE TRIGGER IF NOT EXISTS validate_virtual_participants_cost_units_insert BEFORE
INSERT
    ON virtual_participants
    WHEN json_extract(NEW.operation_cost, '$.incremental_offer_curves.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_cost, '$.decremental_offer_curves.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_virtual_participants_cost_units_update BEFORE
UPDATE
    ON virtual_participants
    WHEN json_extract(NEW.operation_cost, '$.incremental_offer_curves.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.operation_cost, '$.decremental_offer_curves.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

-- point_to_point_bids.spread_bid has the same incremental/decremental
-- offer-curve shape as virtual_participants.operation_cost, guarded the same way.
CREATE TRIGGER IF NOT EXISTS validate_point_to_point_bids_cost_units_insert BEFORE
INSERT
    ON point_to_point_bids
    WHEN json_extract(NEW.spread_bid, '$.incremental_offer_curves.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.spread_bid, '$.decremental_offer_curves.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_point_to_point_bids_cost_units_update BEFORE
UPDATE
    ON point_to_point_bids
    WHEN json_extract(NEW.spread_bid, '$.incremental_offer_curves.power_units') <> 'NATURAL_UNITS'
    OR json_extract(NEW.spread_bid, '$.decremental_offer_curves.power_units') <> 'NATURAL_UNITS'
BEGIN
SELECT
    RAISE(
        ABORT,
        'cost payload power_units must be NATURAL_UNITS.'
    );

END;

-- =============================================================================
-- EmissionsData supplemental-attribute payload guard
-- For TYPE = 'EmissionsData', pollutant/basis/energy_unit must be present and
-- use the schema's enum values; energy_unit is required only for the basis it
-- matches (FUEL_INPUT: MMBTU or GJ; POWER_OUTPUT: MWH), via NULL-safe IS NOT
-- checks. mass_unit is optional and passes when absent.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS validate_supplemental_emissions_insert BEFORE
INSERT
    ON supplemental_attributes
    WHEN NEW.TYPE = 'EmissionsData'
    AND (
        json_extract(NEW.value, '$.mass_unit') NOT IN ('KG', 'LB', 'SHORT_TON', 'METRIC_TON')
        OR json_extract(NEW.value, '$.energy_unit') NOT IN ('MMBTU', 'GJ', 'MWH')
        OR json_extract(NEW.value, '$.pollutant') NOT IN ('CO2', 'CO2E', 'CH4', 'N2O', 'NOX', 'SO2', 'CO', 'VOC', 'PM25', 'PM10', 'HG', 'HAP', 'CUSTOM')
        OR json_extract(NEW.value, '$.basis') NOT IN ('FUEL_INPUT', 'POWER_OUTPUT')
        OR json_extract(NEW.value, '$.pollutant') IS NULL
        OR json_extract(NEW.value, '$.basis') IS NULL
        OR (
            json_extract(NEW.value, '$.basis') = 'FUEL_INPUT'
            AND json_extract(NEW.value, '$.energy_unit') IS NOT 'MMBTU'
            AND json_extract(NEW.value, '$.energy_unit') IS NOT 'GJ'
        )
        OR (
            json_extract(NEW.value, '$.basis') = 'POWER_OUTPUT'
            AND json_extract(NEW.value, '$.energy_unit') IS NOT 'MWH'
        )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'EmissionsData payload must use MassUnit/EnergyUnit/PollutantType/EmissionBasis enum values with a basis-consistent energy_unit (FUEL_INPUT: MMBTU or GJ; POWER_OUTPUT: MWH).'
    );

END;

CREATE TRIGGER IF NOT EXISTS validate_supplemental_emissions_update BEFORE
UPDATE
    ON supplemental_attributes
    WHEN NEW.TYPE = 'EmissionsData'
    AND (
        json_extract(NEW.value, '$.mass_unit') NOT IN ('KG', 'LB', 'SHORT_TON', 'METRIC_TON')
        OR json_extract(NEW.value, '$.energy_unit') NOT IN ('MMBTU', 'GJ', 'MWH')
        OR json_extract(NEW.value, '$.pollutant') NOT IN ('CO2', 'CO2E', 'CH4', 'N2O', 'NOX', 'SO2', 'CO', 'VOC', 'PM25', 'PM10', 'HG', 'HAP', 'CUSTOM')
        OR json_extract(NEW.value, '$.basis') NOT IN ('FUEL_INPUT', 'POWER_OUTPUT')
        OR json_extract(NEW.value, '$.pollutant') IS NULL
        OR json_extract(NEW.value, '$.basis') IS NULL
        OR (
            json_extract(NEW.value, '$.basis') = 'FUEL_INPUT'
            AND json_extract(NEW.value, '$.energy_unit') IS NOT 'MMBTU'
            AND json_extract(NEW.value, '$.energy_unit') IS NOT 'GJ'
        )
        OR (
            json_extract(NEW.value, '$.basis') = 'POWER_OUTPUT'
            AND json_extract(NEW.value, '$.energy_unit') IS NOT 'MWH'
        )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'EmissionsData payload must use MassUnit/EnergyUnit/PollutantType/EmissionBasis enum values with a basis-consistent energy_unit (FUEL_INPUT: MMBTU or GJ; POWER_OUTPUT: MWH).'
    );

END;

-- =============================================================================
-- Bus-domain triggers (AC vs DC)
-- The branch arc-domain triggers are generated (arc_domain in
-- sql_codegen_map.json). A converter has no arc: its bus and dc_bus are checked here.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS enforce_interconnecting_converters_bus_domain_insert BEFORE
INSERT
    ON interconnecting_converters
    WHEN EXISTS (
        SELECT
            1
        FROM
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            (
                e.id = NEW.bus
                AND et.is_dc <> 0
            )
            OR (
                e.id = NEW.dc_bus
                AND et.is_dc <> 1
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'interconnecting_converters.bus must be an AC topology (entity_types.is_dc = 0) and dc_bus a DC bus (is_dc = 1)'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_interconnecting_converters_bus_domain_update BEFORE
UPDATE
    OF bus,
    dc_bus ON interconnecting_converters
    WHEN EXISTS (
        SELECT
            1
        FROM
            entities e
            JOIN entity_types et ON et.name = e.entity_type
        WHERE
            (
                e.id = NEW.bus
                AND et.is_dc <> 0
            )
            OR (
                e.id = NEW.dc_bus
                AND et.is_dc <> 1
            )
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'interconnecting_converters.bus must be an AC topology (entity_types.is_dc = 0) and dc_bus a DC bus (is_dc = 1)'
    );

END;


-- =============================================================================
-- Entity Type Triggers
-- Every entities row pairs a type with the table that holds that type's rows
-- (entity_type_tables). Without the check, a generator row could carry a bus type
-- and pass the topology checks that read entities.entity_type.
-- =============================================================================

CREATE TRIGGER IF NOT EXISTS enforce_entities_type_table_insert BEFORE
INSERT
    ON entities
    WHEN NOT EXISTS (
        SELECT
            1
        FROM
            entity_type_tables
        WHERE
            entity_type = NEW.entity_type
            AND entity_table = NEW.entity_table
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'entities.entity_type must be a type of entities.entity_table (see entity_type_tables)'
    );

END;

-- The vocabulary is fixed: a changed flag or table would break the rows already stored.
CREATE TRIGGER IF NOT EXISTS prevent_entity_types_update BEFORE
UPDATE
    ON entity_types
BEGIN
SELECT
    RAISE(
        ABORT,
        'entity_types rows cannot change; the schema files define them'
    );

END;

-- The vocabulary is fixed: a changed flag or table would break the rows already stored.
CREATE TRIGGER IF NOT EXISTS prevent_entity_type_tables_update BEFORE
UPDATE
    ON entity_type_tables
BEGIN
SELECT
    RAISE(
        ABORT,
        'entity_type_tables rows cannot change; the schema files define them'
    );

END;


-- =============================================================================
-- Type Label Triggers
-- A row that repeats its owner's type must state the owner's entity_type. The
-- attribute unit exemptions and the emissions checks select rows by this label.
-- =============================================================================

CREATE TRIGGER IF NOT EXISTS enforce_attributes_owner_type_insert BEFORE
INSERT
    ON attributes
    WHEN NEW.TYPE IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.entity_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'attributes.TYPE must be the entity_type of entities row attributes.entity_id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_attributes_owner_type_update BEFORE
UPDATE
    OF entity_id, TYPE ON attributes
    WHEN NEW.TYPE IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.entity_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'attributes.TYPE must be the entity_type of entities row attributes.entity_id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attributes_own_type_insert BEFORE
INSERT
    ON supplemental_attributes
    WHEN NEW.TYPE IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attributes.TYPE must be the entity_type of entities row supplemental_attributes.id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attributes_own_type_update BEFORE
UPDATE
    OF id, TYPE ON supplemental_attributes
    WHEN NEW.TYPE IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attributes.TYPE must be the entity_type of entities row supplemental_attributes.id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_plants_own_type_insert BEFORE
INSERT
    ON plants
    WHEN NEW.TYPE IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'plants.TYPE must be the entity_type of entities row plants.id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_plants_own_type_update BEFORE
UPDATE
    OF id, TYPE ON plants
    WHEN NEW.TYPE IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'plants.TYPE must be the entity_type of entities row plants.id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attribute_associations_component_type_insert BEFORE
INSERT
    ON supplemental_attribute_associations
    WHEN NEW.component_type IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.component_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attribute_associations.component_type must be the entity_type of entities row supplemental_attribute_associations.component_id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attribute_associations_component_type_update BEFORE
UPDATE
    OF component_id, component_type ON supplemental_attribute_associations
    WHEN NEW.component_type IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.component_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attribute_associations.component_type must be the entity_type of entities row supplemental_attribute_associations.component_id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attribute_associations_attribute_type_insert BEFORE
INSERT
    ON supplemental_attribute_associations
    WHEN NEW.attribute_type IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.attribute_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attribute_associations.attribute_type must be the entity_type of entities row supplemental_attribute_associations.attribute_id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attribute_associations_attribute_type_update BEFORE
UPDATE
    OF attribute_id, attribute_type ON supplemental_attribute_associations
    WHEN NEW.attribute_type IS NOT (
        SELECT
            entity_type
        FROM
            entities
        WHERE
            id = NEW.attribute_id
    )
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attribute_associations.attribute_type must be the entity_type of entities row supplemental_attribute_associations.attribute_id'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attribute_associations_distinct BEFORE
INSERT
    ON supplemental_attribute_associations
    WHEN NEW.component_id = NEW.attribute_id
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attribute_associations.component_id and attribute_id must differ'
    );

END;

CREATE TRIGGER IF NOT EXISTS enforce_supplemental_attribute_associations_distinct_update BEFORE
UPDATE
    OF component_id, attribute_id ON supplemental_attribute_associations
    WHEN NEW.component_id = NEW.attribute_id
BEGIN
SELECT
    RAISE(
        ABORT,
        'supplemental_attribute_associations.component_id and attribute_id must differ'
    );

END;


-- =============================================================================
-- Transformer Circuit Triggers
-- A transformer owns its circuits, but the foreign key runs from the transformer
-- to the circuit. Deleting the transformer deletes its circuits. Their arcs stay:
-- an arc can carry other branches.
-- =============================================================================
CREATE TRIGGER IF NOT EXISTS delete_two_winding_transformers_circuit
AFTER
    DELETE ON two_winding_transformers FOR EACH ROW
BEGIN
DELETE FROM
    transformer_circuits
WHERE
    id = OLD.circuit;

END;

CREATE TRIGGER IF NOT EXISTS delete_three_winding_transformers_circuits
AFTER
    DELETE ON three_winding_transformers FOR EACH ROW
BEGIN
DELETE FROM
    transformer_circuits
WHERE
    id IN (OLD.primary_circuit, OLD.secondary_circuit, OLD.tertiary_circuit);

END;
