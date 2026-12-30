/** 📥️ Asks the real producer (`projectInputs`, which also serves the native source watch) for one project's named input groups and writes them; with `PRODUCER_TARGET=check` it asks `projectWithDefaults`, as the graph build does, and also writes the check target's inputs. Arguments: project folder, output file. */
import {readFileSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";

const workspace = process.cwd(), library = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const at = (step: string) => console.error(step, Math.round(process.uptime()), "s", Math.round(process.memoryUsage().rss / 1048576), "MB");
at("start");
const inference = await import(join(library, "🕸️graph/📥️inference/🟨️.mjs"));
await inference.libraryBootstrap;
const assembly = await import(join(library, "🕸️graph/📥️inference/🧱️project-assembly/🟨️.mjs"));
at("wired");
const [root, output] = process.argv.slice(2) as [string, string];
const json = JSON.parse(readFileSync(join(workspace, root, "📋️project.json"), "utf8"));
const started = Date.now();
if (process.env.PRODUCER_TARGET !== "check") {
  const groups = await assembly.projectInputs(structuredClone(json), root, workspace, new Map(), undefined, "source");
  at("inferred");
  writeFileSync(output, JSON.stringify({root, groups, seconds: (Date.now() - started) / 1000}, null, 1));
} else {
  const project = await assembly.projectWithDefaults(structuredClone(json), root, resolve(workspace, root), workspace, {}, new Map(), undefined, undefined, undefined, "source", ["check"]);
  at("assembled");
  const target = project.targets.check;
  writeFileSync(output, JSON.stringify({root, groups: project.namedInputs ?? {}, inputs: target.inputs, cache: target.cache, precision: target.metadata?.semio?.inputPrecision, seconds: (Date.now() - started) / 1000}, null, 1));
}
