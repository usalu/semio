/** 🔎️ Lists the script targets the direct run admits whose script's import closure reaches a generator output. Usage: bun check-direct.ts <workspace> */
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { expand, generatorOutputs, walker } from "./computed/module";

const root = resolve(process.argv[2]!);
const read = (path: string) => readFileSync(join(root, path), "utf8");
const json = (path: string) => JSON.parse(read(path));
const git = (...args: string[]) => Bun.spawnSync(["git", "-C", root, "ls-files", "-z", ...args], { stdout: "pipe", maxBuffer: 1 << 28 }).stdout.toString().split("\0").filter(Boolean);
const tracked = new Set(git());
const projects = new Map<string, { dir: string; document: any }>();
for (const path of git("-co", "--exclude-standard")) {
  if (!path.endsWith("📋️project.json") || !existsSync(join(root, path))) continue;
  const document = json(path);
  if (document.name) projects.set(document.name, { dir: dirname(path), document });
}
const graph = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/🧬️schema";
const overlay = json(`${graph}/task-overlay.json`).$defs.execution.const;
const find = (value: any, key: string): any => value && typeof value === "object" ? (key in value ? value[key] : Object.values(value).map((next) => find(next, key)).find((found) => found !== undefined)) : undefined;
const declaredTaxonomy = find(json(`${graph}/🔣️.json`), "taxonomy");
const taxonomy: string = declaredTaxonomy.const ?? declaredTaxonomy;
const contracts: any[] = Object.values(json(taxonomy).generatorContracts ?? {});
const outputs = generatorOutputs(contracts, [...projects].map(([name, { document }]) => [name, document] as const));
const generatorTargets = new Set(contracts.flatMap((contract) => [contract.target, contract.previewTarget, contract.checkTarget]).filter(Boolean));
const isFile = (path: string) => { try { return statSync(path).isFile(); } catch { return false; } };
const listed = git("-co", "--exclude-standard");
const pending = process.argv[3] ? JSON.parse(readFileSync(process.argv[3], "utf8")) : {};
const reach = walker(root, listed, outputs, pending);
for (const [loader, declaration] of Object.entries<any>(pending)) {
  const paths = declaration.loads.flatMap((load: any) => load.path ? expand(load.path, listed) : []);
  const empty = declaration.loads.filter((load: any) => load.path && !expand(load.path, listed).length).map((load: any) => load.path);
  if (empty.length) console.error(`no file: ${loader}: ${empty.join(", ")}`);
  const direct = declaration.loads.flatMap((load: any) => load.path ? outputs.filter((output) => load.path === output.path || load.path.startsWith(`${output.path}/`)).map((output) => output.task) : []);
  declaration.generated = [...new Set([...direct, ...reach(paths).generated])].sort();
}

const owners = new Map<string, string>();
function ownerRefusal(name: string): string {
  const check = () => {
    const project = projects.get(name);
    if (!project) return "unregistered";
    const { dir, document } = project;
    if (contracts.some((contract) => contract.ownerPath === dir)) return "generator owner";
    if (Object.keys(document).some((key) => !overlay.projectFields.includes(key))) return "project field";
    if (overlay.nativeManifests.some((file: string) => existsSync(join(root, dir, file)))) return "native manifest";
    if (overlay.environmentFiles.some((file: string) => existsSync(join(root, file)) || existsSync(join(root, dir, file)))) return "environment file";
    if (existsSync(join(root, dir, overlay.packageManifest)) && overlay.packageTargetField in json(`${dir}/${overlay.packageManifest}`)) return "package targets";
    return "";
  };
  if (!owners.has(name)) owners.set(name, check());
  return owners.get(name)!;
}

const forbidden = /["'\\$`|&;<>()\[\]{}*?!~#]/;
function admitted(name: string, key: string, seen: Set<string>, scripts: { entry: string; words: string[] }[]): string {
  const task = `${name}:${key}`;
  if (seen.has(task)) return "";
  seen.add(task);
  const refusal = ownerRefusal(name);
  if (refusal) return refusal;
  const { dir, document } = projects.get(name)!;
  const target = document.targets?.[key];
  if (!target) return "target absent";
  if (target.executor && !overlay.executors.includes(target.executor)) return "executor";
  if (generatorTargets.has(task)) return "generator target";
  if (target.continuous === true || target.metadata?.semio?.execution?.kind === "orchestration" || target.metadata?.semio?.rustUnit) return "executor kept";
  if (target.executor !== "repo:noop") {
    const options = target.options ?? {};
    if (options.commands || options.nativeOwnerCommand || options.readyWhen || options.ownerArguments) return "executor kept";
    if (!options.program) {
      const command: string | undefined = options.command ?? target.command;
      if (!command) return "no command";
      const words = command.split(" ");
      if (words.shift() !== "repo" || !words[0]?.startsWith("./") || !/\.(ts|mjs|js)$/.test(words[0]) || words.some((word) => !word || forbidden.test(word))) return "shell";
      const cwd = String(options.cwd ?? dir).replace("{projectRoot}", dir).replace("{workspaceRoot}", ".");
      const entry = join(cwd, words[0]);
      if (!isFile(join(root, entry))) return "script absent";
      scripts.push({ entry, words: words.slice(1) });
    }
  }
  for (const dependency of target.dependsOn ?? []) {
    if (typeof dependency !== "string") return "dependency form";
    const at = dependency.lastIndexOf(":");
    const next = admitted(at < 0 ? name : dependency.slice(0, at), at < 0 ? dependency : dependency.slice(at + 1), seen, scripts);
    if (next) return next;
  }
  return "";
}

let total = 0, direct = 0, free = 0;
const statics: Record<string, string[]> = {}, generated: Record<string, string[]> = {}, undeclared: Record<string, string[]> = {}, starting: string[] = [], own: string[] = [];
const starts = /\b(?:spawn|spawnSync|execFile|execFileSync|execSync|fork|runCmd|runOwnedCommand|runTests)\s*\(|\bBun\.spawn(?:Sync)?\s*\(|\bnew Worker\s*\(/;
const started = new Map<string, boolean>();
const startsProcess = (file: string) => { if (!started.has(file)) started.set(file, /\.(?:[cm]?[jt]s|[jt]sx)$/.test(file) && starts.test(read(file))); return started.get(file)!; };
for (const [name, { document }] of projects) for (const key of Object.keys(document.targets ?? {})) {
  total++;
  const task = `${name}:${key}`;
  const scripts: { entry: string; words: string[] }[] = [];
  const planned = new Set<string>();
  if (admitted(name, key, planned, scripts)) continue;
  direct++;
  const reached = scripts.map(({ entry, words }) => reach([entry], words));
  const uncovered = [...new Set(reached.flatMap((row) => [...row.generated]))].filter((task) => !planned.has(task));
  const eager = [...new Set(reached.flatMap((row) => [...row.static]))].filter((task) => !planned.has(task));
  const unknown = [...new Set(reached.flatMap((row) => [...row.undeclared]))];
  if (eager.length) statics[task] = eager;
  if (uncovered.length) generated[task] = uncovered;
  if (unknown.length) undeclared[task] = unknown;
  if (!uncovered.length && !unknown.length) {
    free++;
    if (reached.some((row) => [...row.files].some(startsProcess))) starting.push(task);
    if (scripts.some(({ entry }) => startsProcess(entry))) own.push(task);
  }
}
console.log(JSON.stringify({ projects: projects.size, targets: total, direct, free, static: statics, generated, undeclared, starting, own, declarations: pending }, null, 1));
