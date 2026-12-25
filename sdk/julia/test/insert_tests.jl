function fresh(f, dir)
    db = create_database(joinpath(dir, "t.sqlite"))
    try
        f(db)
    finally
        close(db)
    end
    return nothing
end

function lone_bus(doc)
    bus = first_of(doc, "ACBus")
    delete!(bus, "area")
    delete!(bus, "load_zone")
    return bus
end

const SERVICE_TYPES =
    ("OnlineReserve", "OfflineReserve", "GroupReserve", "TransmissionInterface")

# The golden document plus an online and an offline reserve on a generator, a
# group over both, and an interface on a line, with their memberships.
function with_services(doc::Dict{String, Any})
    comps = doc["components"]
    top = maximum(Int(o["id"]) for objs in values(comps) for o in objs)
    top = max(top, maximum(Int(a["id"]) for a in doc["supplemental_attributes"]))
    online, offline, group, iface = top + 1, top + 2, top + 3, top + 4
    thermal = first_of(doc, "ThermalStandard")["id"]
    line = first_of(doc, "Line")
    service(id, name; fields...) = Dict{String, Any}(
        "id" => id,
        "name" => name,
        "available" => true,
        (String(k) => v for (k, v) in fields)...,
    )
    comps["OnlineReserve"] = Any[service(
        online,
        "online_up";
        time_frame=5.0,
        requirement=10.0,
        reserve_direction="UP",
    )]
    comps["OfflineReserve"] = Any[service(offline, "offline_up"; time_frame=30.0)]
    comps["GroupReserve"] =
        Any[service(group, "group_up"; requirement=0.0, reserve_direction="UP")]
    comps["TransmissionInterface"] = Any[service(
        iface,
        "IFACE";
        active_power_flow_limits=Dict{String, Any}("min" => -100.0, "max" => 100.0),
        violation_penalty=1e5,
        direction_mapping=Dict{String, Any}(line["name"] => -1),
        base_power=100.0,
        power_units="NATURAL_UNITS",
    )]
    pairs = (
        (online, thermal),
        (offline, thermal),
        (group, online),
        (group, offline),
        (iface, line["id"]),
    )
    doc["service_associations"] =
        Any[Dict{String, Any}("service_id" => s, "entity_id" => e) for (s, e) in pairs]
    return doc
end

if HAS_GOLDEN
    @testset "golden $case" for case in CASES
        mktempdir() do dir
            fresh(dir) do db
                report = insert_document!(db, golden(case))
                expected = load_json(joinpath(FIXTURES, "case14_$case.report.json"))
                @test G.report_dict(report) == expected
                dump = load_json(joinpath(FIXTURES, "case14_$case.dump.json"))
                for (table, content) in dump
                    @test count_rows(db, table) == length(content["rows"])
                end
            end
        end
    end

    @testset "ids already stored are named" begin
        mktempdir() do dir
            fresh(dir) do db
                insert_document!(db, golden())
                err = try
                    insert_document!(db, golden())
                catch e
                    e
                end
                @test err isa InsertError
                @test occursin("ids are already in the database", sprint(showerror, err))
            end
        end
    end

    @testset "portfolio sections count one object each" begin
        mktempdir() do dir
            fresh(dir) do db
                doc = golden()
                doc["investment_schedule"] = Dict("2030" => Dict("gen-1" => 100.0))
                doc["aggregation"] = "PowerSystems.Area"
                report = insert_document!(db, doc)
                @test report.unsupported["investment_schedule"] == 1
                @test report.unsupported["aggregation"] == 1
            end
        end
    end

    @testset "strict gap rolls back" begin
        mktempdir() do dir
            fresh(dir) do db
                bus = lone_bus(golden())
                bus["angel"] = 0.1
                @test_throws InsertError insert_component!(db, "ACBus", bus; strict=true)
                @test count_rows(db, "entities") == 0
            end
        end
    end
end

@testset "unsupported type" begin
    mktempdir() do dir
        fresh(dir) do db
            unmapped = [Dict{String, Any}("id" => 1)]
            report = insert_components!(db, "BilateralTransaction", unmapped)
            @test report.unsupported == Dict("BilateralTransaction" => 1)
            @test_throws InsertError insert_components!(
                db,
                "BilateralTransaction",
                unmapped;
                strict=true,
            )
        end
    end
end

if HAS_GOLDEN
    # A power_units field routed to attributes takes the unit of its own row's basis.
    @testset "attribute unit follows the row's power_units ($case)" for case in CASES
        mktempdir() do dir
            fresh(dir) do db
                insert_document!(db, golden(case))
                sql =
                    "SELECT l.power_units, a.unit, a.quantity_kind FROM attributes a " *
                    "JOIN loads l ON l.id = a.entity_id WHERE a.name = 'constant_active_power'"
                rows = [Tuple(r) for r in DBInterface.execute(db, sql)]
                expected = Dict("COMPONENT_BASE" => "pu", "NATURAL_UNITS" => "MW")
                @test !isempty(rows)
                for (basis, unit, quantity_kind) in rows
                    @test (unit, quantity_kind) == (expected[basis], "ActivePower")
                end
            end
        end
    end

    # AGC has no table, so an association row naming one, on either side, is counted
    # under its section instead of failing the document.
    @testset "rows naming an unsupported component" begin
        mktempdir() do dir
            fresh(dir) do db
                doc = golden()
                thermal = first_of(doc, "ThermalStandard")["id"]
                agc, plant = 9001, 9002
                doc["components"]["AGC"] =
                    Any[Dict{String, Any}("id" => agc, "name" => "agc")]
                cc = Dict{String, Any}(
                    "id" => plant,
                    "name" => "cc1",
                    "configuration" => "SeparateShaftCombustionSteam",
                )
                push!(doc["supplemental_attributes"], cc)
                for (c, t) in ((thermal, "ThermalStandard"), (agc, "AGC"))
                    row = Dict{String, Any}(
                        "component_id" => c,
                        "component_type" => t,
                        "attribute_id" => plant,
                        "attribute_type" => "CombinedCycleBlock",
                    )
                    push!(doc["supplemental_attribute_associations"], row)
                end
                doc["combined_cycle_associations"] = Any[
                    Dict{String, Any}(
                        "plant_id" => plant,
                        "entity_id" => e,
                        "role" => "CT",
                        "hrsg_index" => i,
                    ) for (i, e) in enumerate((thermal, agc))
                ]
                report = insert_document!(db, doc)
                @test report.unsupported["AGC"] == 1
                @test report.unsupported["supplemental_attribute_associations"] == 1
                @test report.unsupported["combined_cycle_associations"] == 1
                @test count_rows(db, "combined_cycle_associations") == 1
            end
        end
    end

    # The skip reads ids by the int encoder's rule, so the three SDKs agree on odd ids.
    @testset "unsupported reference id $(repr(ref))" for (agc_id, ref, skipped) in (
        (9001, 9001.0, true),
        ("9001", "9001", false),
        (1, true, false),
        (1e20, 1e20, false),
        (9001, Any[9001], false),
        (9001, Dict{String, Any}("id" => 9001), false),
    )
        mktempdir() do dir
            fresh(dir) do db
                doc = golden()
                agc = Dict{String, Any}("id" => agc_id, "name" => "agc")
                doc["components"]["AGC"] = Any[agc]
                rows = doc["supplemental_attribute_associations"]
                push!(
                    rows,
                    merge(rows[1], Dict("component_id" => ref, "component_type" => "AGC")),
                )
                if skipped
                    report = insert_document!(db, doc)
                    @test report.unsupported["supplemental_attribute_associations"] == 1
                else
                    @test_throws InsertError insert_document!(db, doc)
                    @test_throws r"expected an integer" insert_document!(db, doc)
                end
            end
        end
    end

    @testset "non-object entries of an unsupported type are counted" begin
        mktempdir() do dir
            fresh(dir) do db
                doc = golden()
                doc["components"]["AGC"] = Any[nothing, 5, Any[1]]
                @test insert_document!(db, doc).unsupported["AGC"] == 3
            end
        end
    end

    @testset "non-object entry $(repr(value)) in $where" for where in (
            "ThermalStandard",
            "supplemental_attributes",
            "supplemental_attribute_associations",
            "plant_associations",
            "combined_cycle_associations",
            "trading_hub_associations",
            "service_associations",
        ),
        value in (nothing, 5, Any[1])

        mktempdir() do dir
            fresh(dir) do db
                doc = golden()
                owner = doc
                if haskey(doc["components"], where)
                    owner = doc["components"]
                end
                push!(get!(owner, where, Any[]), value)
                @test_throws InsertError insert_document!(db, doc)
                @test_throws r"not an object" insert_document!(db, doc)
                @test count_rows(db, "entities") == 0
            end
        end
    end
end

if HAS_GOLDEN
    # Review Focus 1
    @testset "duplicate id across types" begin
        mktempdir() do dir
            fresh(dir) do db
                doc = golden()
                bus = lone_bus(doc)
                area = first_of(doc, "Area")
                area["id"] = bus["id"]
                input = Dict{String, Any}(
                    "components" =>
                        Dict{String, Any}("ACBus" => Any[bus], "Area" => Any[area]),
                )
                @test_throws r"ACBus id=" insert_document!(db, input)
                @test count_rows(db, "entities") == 0
            end
        end
    end

    @testset "services and memberships" begin
        mktempdir() do dir
            fresh(dir) do db
                doc = with_services(golden())
                report = insert_document!(db, doc)
                for type_name in SERVICE_TYPES
                    @test report.inserted[type_name] == 1
                    @test !haskey(report.skipped_fields, type_name)
                end
                @test report.inserted["service_associations"] == 5
                @test collect(keys(report.unsupported)) == ["ext"]
                line = first_of(doc, "Line")["id"]
                row = first(
                    DBInterface.execute(
                        db,
                        "SELECT branch_id, direction FROM interface_branch_directions",
                    ),
                )
                @test (row[1], row[2]) == (line, -1)
            end
        end
    end

    # AGC has no table, so its membership rows are counted, not inserted.
    @testset "membership of an unsupported service" begin
        mktempdir() do dir
            fresh(dir) do db
                doc = with_services(golden())
                online = first_of(doc, "OnlineReserve")["id"]
                agc = Dict{String, Any}("id" => online + 10, "name" => "agc")
                doc["components"]["AGC"] = Any[agc]
                push!(
                    doc["service_associations"],
                    Dict{String, Any}("service_id" => online + 10, "entity_id" => online),
                )
                report = insert_document!(db, doc)
                @test report.unsupported["AGC"] == 1
                @test report.unsupported["service_associations"] == 1
                @test report.inserted["service_associations"] == 5
                @test count_rows(db, "service_associations") == 5
            end
        end
    end

    # Review Focus 2
    @testset "dangling bus reference" begin
        mktempdir() do dir
            fresh(dir) do db
                thermal = first_of(golden(), "ThermalStandard")
                thermal["bus"] = 999999
                input = Dict{String, Any}(
                    "components" =>
                        Dict{String, Any}("ThermalStandard" => Any[thermal]),
                )
                @test_throws InsertError insert_document!(db, input)
                @test_throws r"ThermalStandard id=.*FOREIGN KEY" insert_document!(db, input)
                @test count_rows(db, "entities") == 0
            end
        end
    end

    @testset "a connection with foreign keys off still checks them" begin
        mktempdir() do dir
            fresh(dir) do db
                DBInterface.execute(db, "PRAGMA foreign_keys = OFF")
                thermal = first_of(golden(), "ThermalStandard")
                thermal["bus"] = 999999
                input = Dict{String, Any}(
                    "components" =>
                        Dict{String, Any}("ThermalStandard" => Any[thermal]),
                )
                @test_throws r"FOREIGN KEY" insert_document!(db, input)
            end
        end
    end

    @testset "foreign keys off inside an open transaction" begin
        mktempdir() do dir
            fresh(dir) do db
                DBInterface.execute(db, "PRAGMA foreign_keys = OFF")
                DBInterface.execute(db, "BEGIN")
                @test_throws r"foreign keys are off" insert_component!(
                    db,
                    "ACBus",
                    lone_bus(golden()),
                )
                DBInterface.execute(db, "ROLLBACK")
            end
        end
    end

    @testset "invalid attribute id: $message" for (section, row, message) in (
        (
            "supplemental_attributes",
            Dict{String, Any}("id" => 1.5),
            "supplemental attribute: id: expected an integer",
        ),
        (
            "supplemental_attributes",
            Dict{String, Any}("name" => "x"),
            "supplemental attribute: no id",
        ),
        (
            "supplemental_attribute_associations",
            Dict{String, Any}("attribute_type" => "GeographicInfo", "component_id" => 1),
            "supplemental_attribute_associations row: no attribute_id",
        ),
    )
        mktempdir() do dir
            fresh(dir) do db
                input = Dict{String, Any}(section => Any[row])
                @test_throws Regex(message) insert_document!(db, input)
            end
        end
    end

    @testset "a component entry that is not a list" begin
        mktempdir() do dir
            fresh(dir) do db
                input = Dict{String, Any}(
                    "components" =>
                        Dict{String, Any}("ACBus" => Dict{String, Any}("id" => 1)),
                )
                @test_throws r"components.ACBus: not a list" insert_document!(db, input)
            end
        end
    end

    # Review Focus 3
    @testset "integral float ids" begin
        mktempdir() do dir
            fresh(dir) do db
                bus = lone_bus(golden())
                bus["id"] = 5.0
                insert_component!(db, "ACBus", bus)
                row = first(DBInterface.execute(db, "SELECT typeof(id), id FROM entities"))
                @test row[1] == "integer"
                @test row[2] == 5
                arc = Dict{String, Any}("id" => 6, "from_id" => 1.5, "to_id" => 5)
                @test_throws r"expected an integer" insert_component!(db, "Arc", arc)
            end
        end
    end

    @testset "explicit JSON null binds NULL" begin
        mktempdir() do dir
            fresh(dir) do db
                bus = lone_bus(golden())
                bus["base_voltage"] = nothing
                insert_component!(db, "ACBus", bus)
                row = first(DBInterface.execute(db, "SELECT base_voltage FROM ac_buses"))
                @test ismissing(row[1])
            end
        end
    end

    @testset "null sections read as empty" begin
        mktempdir() do dir
            fresh(dir) do db
                doc = golden()
                sections = (
                    "supplemental_attributes",
                    "supplemental_attribute_associations",
                    "plant_associations",
                )
                for key in sections
                    doc[key] = nothing
                end
                report = insert_document!(db, doc)
                @test report.inserted["ThermalStandard"] == 7
                @test count_rows(db, "supplemental_attribute_associations") == 0
                empty = Dict{String, Any}("components" => nothing)
                @test isempty(insert_document!(db, empty).inserted)
            end
        end
    end

    # Review Focus 4
    @testset "reinsert keeps the first copy" begin
        mktempdir() do dir
            fresh(dir) do db
                insert_document!(db, golden())
                before = count_rows(db, "entities")
                @test_throws InsertError insert_document!(db, golden())
                @test count_rows(db, "entities") == before
            end
        end
    end
end

# Review Focus 5
@testset "misspelled field" begin
    mktempdir() do dir
        fresh(dir) do db
            area(id, name, numbr) = Dict{String, Any}(
                "id" => id,
                "name" => name,
                "base_power" => 100.0,
                "power_units" => "NATURAL_UNITS",
                "numbr" => numbr,
            )
            report = insert_component!(db, "Area", area(900, "a", 3))
            @test report.skipped_fields == Dict("Area" => Dict("numbr" => 1))
            @test_throws r"numbr" insert_component!(
                db,
                "Area",
                area(901, "b", 3);
                strict=true,
            )
            report = insert_component!(db, "Area", area(902, "c", nothing))
            @test isempty(report.skipped_fields)
        end
    end
end

@testset "another application_id is refused" begin
    mktempdir() do dir
        path = joinpath(dir, "t.sqlite")
        db = create_database(path)
        DBInterface.execute(db, "PRAGMA application_id = 7")
        message = r"application_id 7.*1397161985.*again from its document"
        @test_throws message insert_document!(db, Dict{String, Any}())
        close(db)
        @test_throws message open_database(path)
    end
end

settings_rows(db) = [
    Tuple(row) for row in DBInterface.execute(
        db,
        "SELECT name, description, frequency, time_series_storage_file FROM system_settings",
    )
]

@testset "the first document writes the settings and a later one reports" begin
    mktempdir() do dir
        fresh(dir) do db
            bad = Dict{String, Any}("frequency" => 0)
            @test_throws r"system_settings" insert_document!(db, bad)
            @test isempty(settings_rows(db))
            first_doc = Dict{String, Any}(
                "name" => "base",
                "frequency" => 60,
                "time_series_storage_file" => "base.h5",
            )
            @test isempty(insert_document!(db, first_doc).unsupported)
            row = [("base", missing, 60.0, "base.h5")]
            @test isequal(settings_rows(db), row)
            later = Dict{String, Any}(
                "name" => "portfolio",
                "description" => "",
                "frequency" => 50,
            )
            @test_throws r"document_fields" insert_document!(db, later; strict=true)
            @test insert_document!(db, later).unsupported == Dict("document_fields" => 2)
            @test isequal(settings_rows(db), row)
        end
    end
end

if HAS_GOLDEN
    @testset "a skipped field with a value is reported" begin
        mktempdir() do dir
            fresh(dir) do db
                bus = lone_bus(golden())
                generator = first_of(golden(), "ThermalStandard")
                generator["bus"] = bus["id"]
                generator["dynamic_injector"] = 5
                doc = Dict{String, Any}(
                    "components" => Dict{String, Any}(
                        "ACBus" => Any[bus],
                        "ThermalStandard" => Any[generator],
                    ),
                )
                @test_throws r"dynamic_injector" insert_document!(db, doc; strict=true)
                report = insert_document!(db, doc)
                @test report.skipped_fields ==
                      Dict("ThermalStandard" => Dict("dynamic_injector" => 1))
            end
        end
    end
end

const DROPPED = JSON.parsefile(
    joinpath(@__DIR__, "..", "..", "..", "test", "dropped_fields_vectors.json");
    dicttype=Dict{String, Any},
)

@testset "each dropped value is in the report" begin
    mktempdir() do dir
        fresh(dir) do db
            report = insert_document!(db, DROPPED["document"])
            expected = DROPPED["report"]
            @test report.inserted == expected["inserted"]
            @test report.skipped_fields == expected["skipped_fields"]
            @test report.unsupported == expected["unsupported"]
            for query in DROPPED["positive_zero"]
                value = only([r[1] for r in DBInterface.execute(db, query)])
                @test value === 0.0
            end
        end
    end
end

const SERIES_IDS = JSON.parsefile(
    joinpath(@__DIR__, "..", "..", "..", "test", "series_id_vectors.json");
    dicttype=Dict{String, Any},
)

@testset "a new series never gets an id that a stored reference names" begin
    mktempdir() do dir
        fresh(dir) do db
            insert_document!(db, SERIES_IDS["first"])
            insert_document!(db, SERIES_IDS["second"])
            sql = "SELECT id FROM time_series_associations ORDER BY id"
            @test [r[1] for r in DBInterface.execute(db, sql)] == SERIES_IDS["series_ids"]
            for (attribute, series) in SERIES_IDS["references"]
                sql =
                    "SELECT json_extract(value, '\$.geo_json.association_id') " *
                    "FROM supplemental_attributes WHERE id = $attribute"
                @test only([r[1] for r in DBInterface.execute(db, sql)]) == series
            end
        end
    end
end

@testset "strict refuses a dropped value" begin
    mktempdir() do dir
        fresh(dir) do db
            for doc in [DROPPED["document"]; DROPPED["strict_refuses"]]
                @test_throws InsertError insert_document!(db, doc; strict=true)
            end
            rows = DBInterface.execute(db, "SELECT count(*) FROM entities")
            @test only([r[1] for r in rows]) == 0
        end
    end
end
