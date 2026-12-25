struct Binding
    segments::Vector{String}
    encoding::Encoding
end

struct UnitArm
    unit::String
    quantity_kind::String
end

"""
How to write one attribute-channel field. `arms` maps the row's value of
`unit_field` (or "" when `unit_field` is empty) to its registered unit; `exempt`
marks a unitless structured value that attribute_identifiers lets through.
"""
struct AttributePlan
    field::String
    unit_field::String
    arms::Dict{String, UnitArm}
    exempt::Bool
end

struct ComponentPlan
    type_name::String
    rank::Int
    entity_sql::String
    row_sql::String
    bindings::Vector{Binding}
    entity_bindings::Vector{Binding}
    attributes::Vector{AttributePlan}
    known_fields::Set{String}
    """
    The keys of each field that is split over columns, such as Y.
    """
    parts::Dict{String, Set{String}}
end

struct AssociationPlan
    section::String
    row_sql::String
    bindings::Vector{Binding}
    references::Vector{String}
end

struct TimeSeriesPlan
    section::String
    row_sql::String
    bindings::Vector{Binding}
    references::Vector{String}
    feature_sql::String
    unsupported_types::Dict{String, String}
    id_offset_sql::String
    named_ids_sql::String
    store_sql::String
    store_rows_sql::String
    values_prefix_sql::String
    exported_stores_sql::String
    table_prefix::String
    export_views::Dict{String, String}
    views_sql::Vector{String}
end

struct Manifest
    schema_user_version::Int
    schema_application_id::Int
    document_fields::Vector{String}
    settings_sql::String
    settings_bindings::Vector{Binding}
    vocabulary::Dict{String, Any}
    components::Dict{String, ComponentPlan}
    attribute_sql::String
    plant_types::Set{String}
    plant_sql::String
    supplemental_attribute_sql::String
    associations::Vector{AssociationPlan}
    time_series::TimeSeriesPlan
    unsupported_sections::Dict{String, String}
    document_keys::Set{String}
    release::String
end

function parse_bindings(raw)
    return Binding[
        Binding(String.(split(b["path"], '.')), ENCODINGS[b["encode"]]) for b in raw
    ]
end

unit_field_name(::Nothing) = ""
unit_field_name(name::AbstractString) = String(name)

function parse_attribute(raw::AbstractDict)
    arms = Dict{String, UnitArm}(
        String(k) => UnitArm(v["unit"], v["quantity_kind"]) for (k, v) in raw["arms"]
    )
    return AttributePlan(
        raw["field"],
        unit_field_name(raw["unit_field"]),
        arms,
        raw["exempt"],
    )
end

function parse_component(type_name::String, raw::AbstractDict)
    bindings = parse_bindings(raw["bindings"])
    attributes = AttributePlan[parse_attribute(a) for a in raw["attributes"]]
    known = Set{String}()
    parts = Dict{String, Set{String}}()
    for b in bindings
        push!(known, first(b.segments))
        if length(b.segments) > 1
            push!(get!(Set{String}, parts, first(b.segments)), b.segments[2])
        end
    end
    for a in attributes
        push!(known, a.field)
    end
    return ComponentPlan(
        type_name,
        raw["rank"],
        raw["entity_sql"],
        raw["row_sql"],
        bindings,
        bindings[1:1],
        attributes,
        known,
        parts,
    )
end

function parse_manifest(raw::AbstractDict)
    components = Dict{String, ComponentPlan}(
        String(n) => parse_component(String(n), e) for (n, e) in raw["components"]
    )
    supplemental = raw["supplemental_attributes"]
    associations = AssociationPlan[
        AssociationPlan(
            a["section"],
            a["row_sql"],
            parse_bindings(a["bindings"]),
            String.(a["references"]),
        ) for a in raw["associations"]
    ]
    ts = raw["time_series"]
    time_series = TimeSeriesPlan(
        ts["section"],
        ts["row_sql"],
        parse_bindings(ts["bindings"]),
        String.(ts["references"]),
        ts["feature_sql"],
        Dict{String, String}(ts["unsupported_types"]),
        ts["id_offset_sql"],
        ts["named_ids_sql"],
        ts["store_sql"],
        ts["store_rows_sql"],
        ts["values_prefix_sql"],
        ts["exported_stores_sql"],
        ts["table_prefix"],
        Dict{String, String}(ts["export_views"]),
        String.(ts["views_sql"]),
    )
    return Manifest(
        raw["schema_user_version"],
        raw["schema_application_id"],
        String.(raw["document_fields"]),
        raw["settings"]["row_sql"],
        parse_bindings(raw["settings"]["bindings"]),
        raw["vocabulary"],
        components,
        raw["attribute_sql"],
        Set{String}(supplemental["plant_types"]),
        supplemental["plant_sql"],
        supplemental["attribute_sql"],
        associations,
        time_series,
        Dict{String, String}(raw["unsupported_sections"]),
        Set{String}(raw["document_keys"]),
        raw["document_skeleton"]["schema_version"],
    )
end

const MANIFEST = Ref{Manifest}()

function manifest()
    if !isassigned(MANIFEST)
        path = joinpath(DATA_DIR, "insert_manifest.json")
        MANIFEST[] = parse_manifest(JSON.parsefile(path; dicttype=Dict{String, Any}))
    end
    return MANIFEST[]
end
