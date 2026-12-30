/** 🧾️ Lists the components of both procedural editors with their crates and roles. Usage: bun list-site-components.ts (from the repo root) */
import { join } from "node:path";
const r = await import(join(process.cwd(), "🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🟦️.ts"));
for (const v of ["generation2d", "generation3d"]) console.log(v, r.playRuntimeComponentIds(r.playScopeTargets(v)).join(" "));
const p: any = await import(join(process.cwd(), "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins/🟦️.ts"));
for (const row of [...p.PLUGIN_BUILD_TARGETS, ...p.EXTENSION_TARGETS]) if (r.playRuntimeComponentIds(r.playScopeTargets("generation2d,generation3d")).includes(row.pluginId)) console.log(JSON.stringify(row));
