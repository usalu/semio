/** 🌔️ Validates the authored ground-projection contours using the independent JSON Schema validator. */
import Ajv from "ajv";
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const catalog = join(staffage, "🗂️catalog");
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const main = read(join(staffage, "🧬️schema", "🔣️.json"));
const style = read(join(staffage, "🧬️schema", "🎭️style", "🔣️.json"));
const validate = new Ajv({ strict: true, allErrors: true }).addSchema(main).addSchema(style).compile({ $ref: `${style.$id}#/$defs/RenditionDocument` });
const manifest = read(join(catalog, "🔣️.json"));
const folders = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const rows: {id: string; style: string; shapes: number; issues: unknown[]}[] = [];
for (const { id, category } of manifest.entries) {
  for (const styleId of ["aquarell", "manga"]) {
    const doc = read(join(catalog, folders.get(category)!, id, "🎭️styles", styleId, "🔣️.json"));
    let shapes = 0;
    const issues: unknown[] = [];
    for (const [scale, rep] of Object.entries(doc.rendition.representations as Record<string, {geometry?: Record<string, {groundProjection?: boolean; id: string; role: string; kind: string; solid?: unknown}[]>}>)) {
      for (const [view, outlines] of Object.entries(rep.geometry ?? {})) {
        for (const shape of outlines) {
          if (!shape.groundProjection) continue;
          shapes++;
          if (shape.role !== "ground" || ["loft", "member", "body"].includes(shape.kind) || shape.solid !== undefined) issues.push(`${scale}/${view}/${shape.id}`);
        }
      }
    }
    if (shapes === 0) continue;
    if (!validate(doc)) issues.push(...(validate.errors?.slice(0, 5) ?? []));
    rows.push({ id, style: styleId, shapes, issues });
  }
}
writeFileSync(join(import.meta.dir, "🗑️generated", "ground-schema-audit.json"), JSON.stringify(rows));
const shapes = rows.reduce((n,r) => n + r.shapes,0);
const failures = rows.filter(r => r.issues.length);
console.log(`${rows.length} renditions, ${shapes} shapes, ${failures.length} renditions with issues`);
if (shapes === 0 || failures.length) process.exitCode = 1;
