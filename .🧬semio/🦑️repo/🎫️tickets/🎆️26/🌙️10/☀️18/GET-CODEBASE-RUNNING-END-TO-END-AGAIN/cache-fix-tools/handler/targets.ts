import { readFileSync, existsSync } from "node:fs";
import { join, resolve } from "node:path";
export const ROOT = "/Users/ueli/Documents/semio";
export const TICKET = resolve(import.meta.dir, "../..");
export type T = { project: string; root: string; target: string; manifest: string; def: any; cwd: string; command: string; script: string | null; words: string[] };
export function loadTargets(): T[] {
  const rows: { project: string; root: string; targets: string[] }[] = JSON.parse(readFileSync(process.env.CF_TARGETS!, "utf8"));
  const out: T[] = [];
  for (const { project, root, targets } of rows) {
    const manifest = join(root, "📋️project.json");
    const json = JSON.parse(readFileSync(join(ROOT, manifest), "utf8"));
    for (const target of targets) {
      const def = json.targets?.[target];
      const command: string = def?.options?.command ?? "";
      const cwd = (def?.options?.cwd ?? root).replace("{projectRoot}", root);
      const script = join(cwd, "📜️script.ts");
      const words = command.replace(/^bun (\.\/)?📜️script\.ts\s*/, "").split(/\s+/).filter(Boolean);
      out.push({ project, root, target, manifest, def, cwd, command, script: existsSync(join(ROOT, script)) ? script : null, words });
    }
  }
  return out;
}
if (import.meta.main) { const ts = loadTargets(); console.log(ts.length, ts.filter((t) => !t.def).length, ts.filter((t) => !t.script).length); }
