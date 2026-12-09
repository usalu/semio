/** 🧪️ TypeScript oracle of the native generated-source preparation: dumps the producers `generatedSourceProducersV1` selects, the local crate closure of `manifestClosureV1` and the order of `localeCompare` for fixed trees into the vectors the Rust tests equal.
 * Run: node --experimental-transform-types lanes-generated-oracle.ts
 */
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, sep } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const library = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library");
const generated = await import(join(library, "🏃️process/🦀️cargo/🏭️generated-sources/🟦️.ts"));
const closure = await import(join(library, "⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts"));
const out = join(library, "🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/🧪️tests/🧫️fixtures/🔣️.json");

const posix = (text: string) => text.split(sep).join("/");
const materialise = (files: Record<string, string>) => {
  const base = mkdtempSync(join(tmpdir(), "generated-oracle-"));
  for (const [name, body] of Object.entries(files)) { mkdirSync(dirname(join(base, name)), { recursive: true }); writeFileSync(join(base, name), body); }
  return base;
};
const scrub = (text: string, base: string) => text.split(base).join("<root>").split(dirname(base)).join("<parent>");

const ids = ["styling-tokens", "a-gen", "a_gen", "a-1", "A-gen", "B-gen", "b-gen", "z", "a", "a1", "a-b", "ab", "A", "aa", "a.b", "a b", "é", "e", "f", "10", "9", "x-10", "x-9", "x_1", "x-1"];
const taxonomyPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json";
const manifest = (name: string, extra = "") => `[package]\nname = "${name}"\nversion = "0.1.0"\n${extra}`;

function producerTree(ids: string[]) {
  const files: Record<string, string> = {
    "Cargo.toml": "[workspace]\nmembers = [\"crates/*\"]\nexclude = [\"crates/excl\"]\n[workspace.dependencies]\nshared = { path = \"crates/shared\" }\n",
    "crates/app/Cargo.toml": manifest("app", "[dependencies]\nlib = { path = \"../lib\" }\nshared = { workspace = true }\n[dev-dependencies]\nvendored = { path = \"../../vendor/v\" }\n[target.'cfg(unix)'.build-dependencies]\nbuilt = { path = \"../../vendor/built\" }\n"),
    "crates/lib/Cargo.toml": manifest("lib"),
    "crates/shared/Cargo.toml": manifest("shared"),
    "crates/excl/Cargo.toml": manifest("excl"),
    "vendor/v/Cargo.toml": manifest("v"),
    "vendor/built/Cargo.toml": manifest("built"),
    "outside/Cargo.toml": manifest("outside"),
  };
  const contracts: Record<string, unknown> = {};
  ids.forEach((id, index) => {
    const owner = `own/${index}`, consumers = index % 3 === 0 ? ["crates/lib"] : index % 3 === 1 ? ["vendor/v"] : ["crates/excl"];
    files[`${owner}/📋️project.json`] = JSON.stringify({ name: `p${index}`, targets: { generate: { executor: "repo:script", options: { cwd: owner, command: `repo ./📜️script.ts --id=${index} out/x` } } } });
    files[`${owner}/📜️script.ts`] = "";
    contracts[id] = { ownership: "owned", ownerPath: owner, target: `p${index}:generate`, ingressPreparation: true, nativeConsumers: consumers };
  });
  contracts["foreign"] = { ownership: "foreign", ownerPath: "own/0", target: "p0:generate", ingressPreparation: true, nativeConsumers: ["crates/lib"] };
  contracts["not-ingress"] = { ownership: "owned", ownerPath: "own/0", target: "p0:generate", ingressPreparation: false, nativeConsumers: ["crates/lib"] };
  contracts["far"] = { ownership: "owned", ownerPath: "own/0", target: "p0:generate", ingressPreparation: true, nativeConsumers: ["outside"] };
  contracts["no-consumers"] = { ownership: "owned", ownerPath: "own/0", target: "p0:generate", ingressPreparation: true };
  files[taxonomyPath] = JSON.stringify({ generatorContracts: contracts });
  return { files, contracts };
}

const { files, contracts } = producerTree(ids);
const base = materialise(files);
const selections: unknown[] = [];
try {
  for (const row of ["crates/app/Cargo.toml", "Cargo.toml", "crates/lib/Cargo.toml", "crates/excl/Cargo.toml", "vendor/v/Cargo.toml", "outside/Cargo.toml", "../elsewhere/Cargo.toml"]) {
    const result = generated.generatedSourceProducersV1(base, join(base, row), contracts);
    selections.push({ manifest: row, producers: result.map((item: any) => ({ id: item.id, target: item.target, cwd: item.cwd, owner: item.owner, args: item.args })) });
  }
} finally { rmSync(base, { recursive: true, force: true }); }

const failures: unknown[] = [];
const failure = (name: string, mutate: (files: Record<string, string>) => void, link?: (base: string) => void) => {
  const tree = producerTree(["only"]);
  mutate(tree.files);
  const root = materialise(tree.files);
  try {
    link?.(root);
    const contractsLocal = JSON.parse(tree.files[taxonomyPath]!).generatorContracts;
    let message: string | null = null;
    try { generated.generatedSourceProducersV1(root, join(root, "crates/lib/Cargo.toml"), contractsLocal); } catch (error: any) { message = scrub(error.message, root); }
    failures.push({ name, files: tree.files, link: Boolean(link), message });
  } finally { rmSync(root, { recursive: true, force: true }); }
};
const projectWith = (patch: (project: any) => void) => (files: Record<string, string>) => { const project = JSON.parse(files["own/0/📋️project.json"]!); patch(project); files["own/0/📋️project.json"] = JSON.stringify(project); };
failure("a plain target is selected", () => {});
failure("another executor is refused", projectWith((p) => { p.targets.generate.executor = "other"; }));
failure("a command that is not repo is refused", projectWith((p) => { p.targets.generate.options.command = "bun ./📜️script.ts"; }));
failure("a script that is not relative is refused", projectWith((p) => { p.targets.generate.options.command = "repo script.ts"; }));
failure("a script with another extension is refused", projectWith((p) => { p.targets.generate.options.command = "repo ./x.sh"; }));
failure("a shell metacharacter in an argument is refused", projectWith((p) => { p.targets.generate.options.command = "repo ./📜️script.ts a;b"; }));
failure("a project of another name is refused", projectWith((p) => { p.name = "elsewhere"; }));
failure("a target without options.cwd is refused", projectWith((p) => { delete p.targets.generate.options.cwd; }));
failure("an owner path with a dot segment escapes", (f) => { const c = JSON.parse(f[taxonomyPath]!); c.generatorContracts.only.ownerPath = "own/../own/0"; f[taxonomyPath] = JSON.stringify(c); });
failure("an owner without a project file is not physical", (f) => { const c = JSON.parse(f[taxonomyPath]!); c.generatorContracts.only.ownerPath = "own/missing"; f[taxonomyPath] = JSON.stringify(c); });
failure("an owner path beyond 256 characters is refused", (f) => { const long = "d".repeat(120) + "/" + "e".repeat(120); const c = JSON.parse(f[taxonomyPath]!); c.generatorContracts.only.ownerPath = "own/" + long; f[taxonomyPath] = JSON.stringify(c); });
failure("a symlinked project file is not physical", () => {}, (root) => { rmSync(join(root, "own/0/📋️project.json")); symlinkSync(join(root, "own/1/../0/📜️script.ts"), join(root, "own/0/📋️project.json")); });

const cases = [
  { name: "members, path dependencies, workspace inheritance, target tables and dev dependencies", files: { ...producerTree(["g"]).files }, roots: [["crates/app"], ["crates/lib"], ["."], ["vendor/v"], ["crates/app", "outside"]] },
  {
    name: "a package pointing at its workspace, nested globs and an excluded member",
    files: {
      "Cargo.toml": "[workspace]\nmembers = [\"group/*/crate\", \"solo\", \"missing-member\"]\nexclude = [\"group/b/crate\"]\n",
      "group/a/crate/Cargo.toml": manifest("ga", "workspace = \"../../..\"\n[dependencies]\nlocal = { path = \"../../../loose\" }\n"),
      "group/b/crate/Cargo.toml": manifest("gb"),
      "group/c/crate/Cargo.toml": manifest("gc"),
      "solo/Cargo.toml": manifest("solo", "[workspace]\n"),
      "loose/Cargo.toml": manifest("loose", "[dev-dependencies]\nonly-dev = { path = \"../devonly\" }\n"),
      "devonly/Cargo.toml": manifest("devonly"),
      "virtual/Cargo.toml": "[workspace]\nmembers = []\n",
    },
    roots: [["group/a/crate"], ["solo"], ["virtual"], ["loose"], ["."]],
  },
  { name: "a path dependency that leaves the repository", files: { "app/Cargo.toml": manifest("app", "[dependencies]\nx = { path = \"../../out\" }\n") }, roots: [["app"]] },
  { name: "a path dependency without a manifest", files: { "app/Cargo.toml": manifest("app", "[dependencies]\nx = { path = \"../nowhere\" }\n") }, roots: [["app"]] },
  { name: "a manifest without package or workspace", files: { "app/Cargo.toml": "[dependencies]\n" }, roots: [["app"]] },
];
const closures: unknown[] = [];
for (const row of cases) {
  const root = materialise(row.files);
  try {
    for (const roots of row.roots) {
      let crates: string[] | null = null, message: string | null = null;
      try { crates = closure.manifestClosureV1(root, roots, { scope: "workspace", tests: true }).crates.map((crate: any) => crate.directory); } catch (error: any) { message = scrub(error.message, root); }
      closures.push({ name: row.name, files: row.files, roots, crates, message });
    }
  } finally { rmSync(root, { recursive: true, force: true }); }
}

const order = [...ids, "foo-bar", "foo_bar", "foo bar", "Foo", "foo", "FOO", "a-", "-a", "_a", "1", "11", "2"].sort((left, right) => left.localeCompare(right));
const unsorted = [...ids, "foo-bar", "foo_bar", "foo bar", "Foo", "foo", "FOO", "a-", "-a", "_a", "1", "11", "2"].reverse();
void symlinkSync;
writeFileSync(out, JSON.stringify({ version: 1, ids, tree: files, selections, failures, closures, localeOrder: { unsorted, sorted: order } }, null, 1) + "\n");
console.log("generated vectors written", out);
