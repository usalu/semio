import type { IfcCatalog } from "../🟦️.ts";

/** 🧬 Project concrete IfcRoot Name slots from the pinned inherited declarations. */
export function nameRoles(catalog: IfcCatalog): readonly (readonly [string, number])[] {
  if (catalog.schema !== "IFC4X3_ADD2") throw new Error("Name roles require IFC4X3_ADD2");
  const result: [string, number][] = [];
  for (const id of Object.keys(catalog.entities).sort()) {
    if (!/^[A-Z][A-Z0-9_]*$/u.test(id)) throw new Error("Invalid catalog entity key");
    const entity = catalog.entities[id]!;
    if (entity.abstractEntity) continue;
    let current: string | null = id;
    const seen = new Set<string>();
    let root = false;
    while (current !== null) {
      if (seen.has(current) || seen.size >= 32) throw new Error("Invalid catalog ancestry");
      seen.add(current);
      const declaration: IfcCatalog["entities"][string] | undefined = catalog.entities[current];
      if (!declaration) throw new Error("Missing catalog ancestor");
      if (current === "IFCROOT") { root = true; break; }
      current = declaration.supertype;
    }
    if (!root) continue;
    const names = entity.allAttributes.map((attribute, index) => ({ attribute, index })).filter(({ attribute }) => attribute.name === "Name");
    if (names.length !== 1) continue;
    const { attribute, index } = names[0]!;
    if (attribute.declaredBy === "IfcRoot" && attribute.optional && !attribute.derived && attribute.typeExpr.kind === "named" && attribute.typeExpr.name === "IFCLABEL") result.push([id, index]);
  }
  return result;
}

/** 🦀️ Render the immutable, sorted Rust lookup table from the same projection. */
export function renderNameRolesRust(catalog: IfcCatalog): string {
  return `//! 🧬️ Generated concrete IFC4X3 IfcRoot Name roles; regenerate with catalog pack-all.\n\npub(super) static ROOT_NAME_ROLES: &[(&str, usize)] = &[\n${nameRoles(catalog).map(([id, index]) => `    ("${id}", ${index}),\n`).join("")}];\n`;
}
