import { dirname, join, relative, resolve } from "node:path";

const root = process.cwd();
const scope = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts";
const scan = Bun.spawn(["rg", "--files", scope, "-g", "Cargo.toml"], { stdout: "pipe", stderr: "inherit" });
const manifests = (await new Response(scan.stdout).text()).trim().split("\n");
if (await scan.exited !== 0) throw Error("Could not enumerate stdio Cargo manifests");

function defaults(features) {
  const active = new Set();
  const pending = ["default"];
  for (const name of pending) {
    if (active.has(name) || !Object.hasOwn(features, name)) continue;
    active.add(name);
    pending.push(...features[name]);
  }
  return [...active].sort();
}

const jobs = [];
for (const path of manifests) {
  const manifest = Bun.TOML.parse(await Bun.file(path).text());
  const crate = manifest.package?.name;
  if (!crate || !/^semio-s-artifact-stdio-(pdf|xlsx)(?:-|$)/u.test(crate)) continue;
  const directory = dirname(resolve(path));
  const entry = join(directory, manifest.lib?.path ?? "src/lib.rs");
  if (!manifest.lib && !await Bun.file(entry).exists()) continue;
  jobs.push({ crate, unit: "library", entry: relative(root, entry), manifestDirectory: directory, features: defaults(manifest.features ?? {}) });
}
if (jobs.length === 0) throw Error("The stdio library census is empty");
console.log(JSON.stringify(jobs.sort((a, b) => a.crate.localeCompare(b.crate))));
