import { readFileSync, existsSync } from "node:fs";
import { join, resolve } from "node:path";
export const ROOT = "/Users/ueli/Documents/semio";
export const TICKET = resolve(import.meta.dir, "..");
export type T = { project: string; root: string; target: string; manifest: string; def: any; cwd: string; command: string; script: string | null; words: string[] };
export function loadTargets(): T[] {
  const text = readFileSync(join(TICKET, "bzl-stage-uncached-report.md"), "utf8");
  const out: T[] = [];
  for (const m of text.matchAll(/^- `([^`]+)` \(`([^`]+)`\): (.*)$/gm)) {
    const [, project, root, list] = m;
    const manifest = join(root!, "📋️project.json");
    const json = JSON.parse(readFileSync(join(ROOT, manifest), "utf8"));
    for (const t of list!.matchAll(/`([^`]+)`/g)) {
      const target = t[1]!;
      const def = json.targets?.[target];
      const command: string = def?.options?.command ?? "";
      const cwd = (def?.options?.cwd ?? root!).replace("{projectRoot}", root!);
      const script = join(cwd, "📜️script.ts");
      const words = command.replace(/^bun (\.\/)?📜️script\.ts\s*/, "").split(/\s+/).filter(Boolean);
      out.push({ project, root: root!, target, manifest, def, cwd, command, script: existsSync(join(ROOT, script)) ? script : null, words });
    }
  }
  return out;
}
if (import.meta.main) { const ts = loadTargets(); console.log(ts.length, ts.filter((t) => !t.def).length, ts.filter((t) => !t.script).length); }
