import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import type { Encoding } from "./encode.js";

export const DATA_DIR = fileURLToPath(new URL("../data/", import.meta.url));

export interface Binding { path: string; encode: Encoding }
export interface UnitArm { unit: string; quantity_kind: string }
// arms maps the row's value of unit_field ("" when unit_field is null) to its
// registered unit; exempt marks a unitless structured value attribute_identifiers allows.
export interface AttributePlan {
  field: string;
  unit_field: string | null;
  arms: Record<string, UnitArm>;
  exempt: boolean;
}
export interface ComponentPlan {
  typeName: string;
  rank: number;
  entity_sql: string;
  row_sql: string;
  bindings: Binding[];
  entityBindings: Binding[];
  attributes: AttributePlan[];
  knownFields: Set<string>;
  /** The keys of each field that is split over columns, such as Y. */
  parts: Map<string, Set<string>>;
}
export interface AssociationPlan { section: string; row_sql: string; bindings: Binding[]; references: string[] }
export interface TimeSeriesPlan extends AssociationPlan {
  feature_sql: string;
  unsupported_types: Record<string, string>;
  id_offset_sql: string;
  named_ids_sql: string;
  store_sql: string;
  store_rows_sql: string;
}
export interface Manifest {
  schema_user_version: number;
  schema_application_id: number;
  document_fields: string[];
  document_keys: string[];
  document_skeleton: { schema_version: string };
  settings: { row_sql: string; bindings: Binding[] };
  vocabulary: {
    entity_types: { name: string; is_topology: boolean; is_dc: boolean }[];
    [table: string]: unknown;
  };
  components: Record<string, ComponentPlan>;
  attribute_sql: string;
  supplemental_attributes: { plant_types: string[]; plant_sql: string; attribute_sql: string };
  associations: AssociationPlan[];
  time_series: TimeSeriesPlan;
  unsupported_sections: Record<string, string>;
}

let cached: Manifest | undefined;

export function dataText(name: string): string {
  return readFileSync(DATA_DIR + name, "utf-8");
}

export function loadManifest(): Manifest {
  if (cached) return cached;
  const raw = JSON.parse(dataText("insert_manifest.json"));
  const components: Record<string, ComponentPlan> = {};
  for (const [typeName, entry] of Object.entries<any>(raw.components)) {
    const knownFields = new Set<string>([
      ...entry.bindings.map((b: Binding) => b.path.split(".")[0]),
      ...entry.attributes.map((a: AttributePlan) => a.field),
    ]);
    const parts = new Map<string, Set<string>>();
    for (const b of entry.bindings as Binding[]) {
      const [field, part] = b.path.split(".");
      if (part !== undefined) parts.set(field, (parts.get(field) ?? new Set<string>()).add(part));
    }
    components[typeName] = {
      parts,
      ...entry,
      typeName,
      entityBindings: entry.bindings.slice(0, 1),
      knownFields,
    };
  }
  cached = { ...raw, components } as Manifest;
  return cached;
}
