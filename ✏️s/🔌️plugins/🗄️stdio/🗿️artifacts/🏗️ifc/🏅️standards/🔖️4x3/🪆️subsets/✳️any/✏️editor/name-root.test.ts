import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./name-root-cases.json" with { type: "json" };
import schema from "./name-root.schema.json" with { type: "json" };
import { nameRoles, renderNameRolesRust } from "../../../../../📚️catalog/🛠️extract/name-roles.ts";

type Entity = { supertype: string | null; abstractEntity: boolean; allAttributes: { name: string; declaredBy: string; typeExpr: { kind: string; name?: string | null }; optional: boolean; derived: boolean }[] };

test("concrete IfcRoot Name vectors agree with the catalog and recursive SQLite ancestry", async () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  const catalog = await Bun.file(new URL("../🧬️schema/📚️catalog/🔣️.json", import.meta.url)).json();
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE entity(id TEXT PRIMARY KEY, parent TEXT, abstract INTEGER); CREATE TABLE attribute(owner TEXT, ordinal INTEGER, name TEXT, declared TEXT, kind TEXT, type_name TEXT, optional INTEGER, derived INTEGER)");
    const insertEntity = db.query("INSERT INTO entity VALUES (?1,?2,?3)");
    const insertAttribute = db.query("INSERT INTO attribute VALUES (?1,?2,?3,?4,?5,?6,?7,?8)");
    db.transaction(() => {
      for (const [id, source] of Object.entries(catalog.entities) as [string, Entity][]) {
        insertEntity.run(id, source.supertype, Number(source.abstractEntity));
        for (const [ordinal, attribute] of source.allAttributes.entries()) {
          insertAttribute.run(id, ordinal, attribute.name, attribute.declaredBy, attribute.typeExpr.kind, attribute.typeExpr.name ?? null, Number(attribute.optional), Number(attribute.derived));
        }
      }
    })();
    const law = db.query<{ ordinal: number }, [string, string, number]>(`WITH RECURSIVE ancestry(id,parent) AS (
      SELECT id,parent FROM entity WHERE id=?1 UNION ALL SELECT e.id,e.parent FROM entity e JOIN ancestry a ON e.id=a.parent
    ) SELECT a.ordinal FROM entity e JOIN attribute a ON a.owner=e.id
      WHERE e.id=?1 AND e.abstract=0 AND EXISTS(SELECT 1 FROM ancestry WHERE id='IFCROOT')
        AND a.name='Name' AND a.declared='IfcRoot' AND a.kind='named' AND a.type_name='IFCLABEL'
        AND a.optional=1 AND a.derived=0 AND ?2 IN ('String','Unset') AND ?3=0
        AND (SELECT COUNT(*) FROM attribute WHERE owner=e.id AND name='Name')=1`);
    for (const row of fixture.cases) expect(law.get(row.entity, row.valueKind, Number("complex" in row && row.complex))?.ordinal ?? null, row.entity + " " + row.valueKind).toBe(row.index);
    const projected = new Map(nameRoles(catalog));
    for (const id of Object.keys(catalog.entities)) expect(projected.get(id) ?? null, id).toBe(law.get(id, "String", 0)?.ordinal ?? null);
    const semantics = await Bun.file(new URL("../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/🔎️semantics/🔣️.json", import.meta.url)).json();
    const nameDescriptor = semantics.attributes.find((attribute: { id: string }) => attribute.id === "name");
    expect(nameDescriptor?.family).toBe("root");expect(nameDescriptor?.editable).toBe(true);
    for (const [id, index] of projected) expect(index, id).toBe(nameDescriptor.index);
    expect(await Bun.file(new URL("../🧬️schema/📚️catalog/root-name-roles.rs", import.meta.url)).text()).toBe(renderNameRolesRust(catalog));
    expect(() => nameRoles({ ...catalog, schema: "OTHER" })).toThrow();
    expect(() => nameRoles({ ...catalog, entities: { IFCLOOP: { ...catalog.entities.IFCWALL, supertype: "IFCLOOP" } } })).toThrow();
    expect(() => nameRoles({ ...catalog, entities: { IFCMISSING: { ...catalog.entities.IFCWALL, supertype: "IFCABSENT" } } })).toThrow();
  } finally { db.close(); }
});
