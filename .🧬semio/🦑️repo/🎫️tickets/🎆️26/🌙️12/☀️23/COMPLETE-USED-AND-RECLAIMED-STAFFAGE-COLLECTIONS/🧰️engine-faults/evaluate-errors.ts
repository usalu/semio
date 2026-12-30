import { join, resolve } from "node:path";
const S = resolve(import.meta.dir, "../../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const { catalog, sweep } = await import(join(S, "🧪️tests/🧰️support/🧊️three-views/🟦️.ts"));
for (const id of ["parent-with-stroller", "person-pushing-bicycle"]) { const f = sweep(catalog([id])[0], 50, () => {}).filter((x: any) => x.check === "evaluate"); console.log(id, f.length, JSON.stringify(f.slice(0, 3)).slice(0, 900)); }
