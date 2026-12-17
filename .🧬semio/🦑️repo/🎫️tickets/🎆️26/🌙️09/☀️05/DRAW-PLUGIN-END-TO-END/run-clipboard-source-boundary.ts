/** 🧪️ Runs the staged patch in memory against the real browser modules. */
import {plugin} from "bun";
import {applyPatch, parsePatch} from "diff";
import {resolve} from "node:path";
const patch = await Bun.file(new URL("clipboard-source-boundary.DRAFT.patch", import.meta.url)).text();
const overlay = new Map<string,string>();
for (const part of parsePatch(patch)) {
  const path = resolve(part.newFileName!.replace(/^b\//, ""));
  const value = applyPatch(await Bun.file(path).text(), part);
  if (value === false) throw Error(`patch no longer applies: ${path}`);
  overlay.set(path, value);
}
plugin({name:"clipboard-source-overlay",setup(build){build.onLoad({filter:/\.ts$/},async args => ({contents:overlay.get(resolve(args.path)) ?? await Bun.file(args.path).text(),loader:"ts"}));}});
await import("./test-clipboard-source-boundary.ts");
