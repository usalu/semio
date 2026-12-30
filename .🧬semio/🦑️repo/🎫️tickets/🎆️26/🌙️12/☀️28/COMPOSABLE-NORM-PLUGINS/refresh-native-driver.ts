import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const fixturePath = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧪️tests/🧫️fixtures/🔣️real.json";
const plannerPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
const base = "🌎️hub/🧩️compositions/📕️norm/";
const suffix = "/🧩️component/📦️packages/🦀️rust/Cargo.toml";
const composition = JSON.parse(readFileSync(base + "🧩️composition/🔣️.json", "utf8"));
const rows = composition.owners.map((owner: {id:string;root:string}) => ({ id: owner.id, name: `semio-hub-${owner.id}-component`, path: base + owner.root + suffix }));
const fixture = JSON.parse(readFileSync(fixturePath, "utf8"));
const isNorm = (path:string) => path.startsWith(base) && path.endsWith(suffix);
const files: Record<string, string> = {};
let inserted = false;
for (const [path, content] of Object.entries(fixture.files)) {
  if (isNorm(path)) {
    if (!inserted) for (const row of rows.toSorted((a:{path:string},b:{path:string}) => a.path.localeCompare(b.path))) files[row.path] = readFileSync(row.path, "utf8");
    inserted = true;
  } else files[path] = content as string;
}
if (!inserted) throw Error("Missing recorded Norm inputs");
fixture.files = files;
fixture.collationSample.sorted = [...fixture.collationSample.sorted.filter((path:string) => !isNorm(path)), ...rows.map((row:{path:string}) => row.path)].sort((a:string,b:string) => a.localeCompare(b));
fixture.collationSample.reversed = [...fixture.collationSample.sorted].reverse();
const workspace = fixture.workspaces.find((row:{manifest:string}) => row.manifest === "{root}/🌎️hub/Cargo.toml");
const old = workspace.packages.filter((name:string) => name.startsWith("semio-hub-norm-"));
workspace.packages = [...workspace.packages.filter((name:string) => !old.includes(name)), ...rows.map((row:{name:string}) => row.name)].sort();
for (const name of old) { delete workspace.manifests[name]; delete workspace.pluginIds[name]; }
for (const row of rows) { workspace.manifests[row.name] = "{root}/" + row.path; workspace.pluginIds[row.name] = row.id; }
workspace.manifests = Object.fromEntries(Object.entries(workspace.manifests).sort(([a],[b]) => a.localeCompare(b)));
workspace.pluginIds = Object.fromEntries(Object.entries(workspace.pluginIds).sort(([a],[b]) => a.localeCompare(b)));
fixture.componentCount += rows.length - old.length;
fixture.recordedFrom = "TypeScript componentWorkspacesV1 and componentPassPlanV1 over a recorded manifest snapshot; Norm inputs and all plan outputs refreshed from the authored Norm owners and current TypeScript planner";
const {componentPassPlanV1} = await import(pathToFileURL(resolve(plannerPath)).href);
const workspaces = JSON.parse(JSON.stringify(fixture.workspaces).replaceAll("{root}", root));
const clean = (value:unknown) => JSON.parse(JSON.stringify(value).replaceAll(root, "{root}"));
for (const mode of ["release", "prototype"] as const) fixture.plans[mode] = clean(componentPassPlanV1(root, undefined, mode, workspaces, undefined, true));
const ids = rows.map((row:{id:string}) => row.id).sort();
fixture.selections = fixture.selections.filter((row:{ids:string[]}) => !row.ids.some(id => id.startsWith("norm-")));
fixture.selections.push({ids});
for (const selection of fixture.selections) for (const mode of ["release", "prototype"] as const) selection[mode] = clean(componentPassPlanV1(root, new Set(selection.ids), mode, workspaces, undefined, true));
const out = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/COMPOSABLE-NORM-PLUGINS/🗑️generated";
mkdirSync(out, {recursive:true});
writeFileSync(out + "/real.json", JSON.stringify(fixture, null, 1) + "\n");
