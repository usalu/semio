// keys5-g target-run (copy of oracle2-g's, plus the by-design seed classes of oracle-seeds.mjs: root markers, dependency membership, cargo workspace preparation and the cargo token's own reads; reports to 🗑️generated/keys5-g)
// oracle2-g target-run (copy of undeclared-g's, now through the staged read-oracle module CLI only): ONE cached target's action command under the read oracle (kernel-enforced on macOS) with the target's EFFECTIVE declared key as the allow list, graph-free.
// usage: bun target-run.mjs <tag> <closure.jsonl> <id> <measure-list-file> [--rounds N] [--timeout S] [--dry] [--no-seed]
// Allow list = declared+inferred key (measure.mjs) + the root files the Bazel route adds (bunfig.toml, bun.lock, package.json, tsconfig.json, rustfmt.toml: validated against the generated BUILD srcs of ui-styling-tokens:generate)
// + outputs of the dependency targets (dependentTasksOutputFiles) + the BY-DESIGN classes (scheduling prefixes, executor-command implementation scope, the target's own outputs,
// the full static import closure of the entry script = modules the router slice leaves out). Every denial that remains is an undeclared read the key does not cover. Streams; RSS guard 500 MB.
import {readFileSync, writeFileSync, existsSync, readdirSync, statSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
const O2DIR = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️18/GET-CODEBASE-RUNNING-END-TO-END-AGAIN/oracle2-g-tools";
const {staticClosure, WORKSPACE} = await import(`${O2DIR}/static-closure.mjs`);
const {scopeSet} = await import(`${O2DIR}/scope-set.mjs`);
const {seedClassesV1} = await import("./oracle-seeds.mjs");
import {buildSchedulingPrefixesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🗓️scheduling/🟦️.ts";

const C = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️18/GET-CODEBASE-RUNNING-END-TO-END-AGAIN", G = `${WORKSPACE}/${C}/🗑️generated/keys5-g`, T = `${WORKSPACE}/${C}/undeclared-g-tools`, O2 = `${WORKSPACE}/${C}/oracle2-g-tools`;
const R = "🧰️framework/🛍️products/🦑️repo", CLI = process.env.ORACLE2_CLI ?? `${WORKSPACE}/${R}/🔨️modules/📚️library/🏗️build/📥️inputs/🔭️read-oracle/🚪️cli/🟦️.ts`;
const [tag, closureFile, id, listFile, ...flags] = process.argv.slice(2);
const flag = (name, fallback) => { const at = flags.indexOf(`--${name}`); return at < 0 ? fallback : flags[at + 1]; };
const dry = flags.includes("--dry"), seed = !flags.includes("--no-seed");
const ROOT_FILES = ["bunfig.toml", "bun.lock", "package.json", "tsconfig.json", "rustfmt.toml"];

const rows = new Map(readFileSync(closureFile, "utf8").split("\n").filter(Boolean).map((line) => { const row = JSON.parse(line); return [row.id, row]; }));
const row = rows.get(id);
if (!row || row.missing) throw new Error(`target ${id} not in ${closureFile}`);

function split(text) {
  const words = []; let current = "", quote = "", started = false;
  for (const char of text) {
    if (quote) { if (char === quote) quote = ""; else current += char; }
    else if (char === '"' || char === "'") { quote = char; started = true; }
    else if (/\s/u.test(char)) { if (started || current) { words.push(current); current = ""; started = false; } }
    else { current += char; started = true; }
  }
  if (started || current) words.push(current);
  return words;
}
const prototypeEnv = row.configurations?.prototype?.execution?.env ?? {};
const executionEnv = row.execution?.env ?? {};
const cwd = row.execution?.cwd ?? ".";
const words = split(row.execution.command);
if (words[0] !== "repo") throw new Error(`command does not start with repo: ${row.execution.command.slice(0, 80)}`);
const command = ["/Users/ueli/.local/bin/repo", ...words.slice(1)];
const entries = words.slice(1).filter((word) => /\.(ts|mjs|js)$/u.test(word)).map((word) => (word.startsWith("/") ? word : join(WORKSPACE, cwd, word)));

const lines = (path) => readFileSync(path, "utf8").split("\n").filter(Boolean);
const allow = new Set([...lines(listFile), ...ROOT_FILES, ...(flag("extra", "") ? lines(flag("extra", "")) : [])]);
const declared = allow.size;
const trees = new Set();
const prefixes = buildSchedulingPrefixesV1();
for (const prefix of prefixes) trees.add(prefix.replace(/\/$/u, ""));
const expandOutput = (pattern, base) => {
  const path = pattern.replace("{workspaceRoot}/", "").replace("{projectRoot}", base);
  if (/[*?{]/u.test(path)) return [];
  return [path];
};
const closureIds = []; { const seen = new Set(), queue = [id]; while (queue.length) { const next = queue.pop(); if (seen.has(next)) continue; seen.add(next); closureIds.push(next); for (const dependency of rows.get(next)?.dependsOn ?? []) queue.push(dependency); } }
const own = new Set(), dependencyOutputs = new Set();
for (const dependency of closureIds) {
  const entry = rows.get(dependency);
  if (!entry || entry.missing) continue;
  for (const output of entry.outputs ?? []) for (const path of expandOutput(output, entry.root)) (dependency === id ? own : dependencyOutputs).add(path);
}
const scopeFiles = scopeSet(), full = staticClosure(entries);
let seeded = { scheduling: prefixes.length, scope: 0, own: own.size, dependencyOutputs: dependencyOutputs.size, inert: 0 };
const base = new Set(allow);
const seedClasses = await seedClassesV1({root: WORKSPACE, cargoManifest: row.execution?.nativeOwnerCommand?.manifest});
seeded.classes = Object.fromEntries(Object.entries(seedClasses).map(([name, files]) => [name, files.length]));
for (const path of [...own, ...dependencyOutputs]) trees.add(path);
const inert = full.filter((path) => !base.has(path) && !prefixes.some((prefix) => path.startsWith(prefix)) && !scopeFiles.has(path));
if (seed) { for (const files of Object.values(seedClasses)) for (const path of files) allow.add(path); for (const path of scopeFiles) if (existsSync(join(WORKSPACE, path))) { allow.add(path); seeded.scope++; } for (const path of full) { allow.add(path); } seeded.inert = inert.length; }
const allowFile = `${G}/reports/${tag}.allow`;
writeFileSync(allowFile, [...allow].filter((path) => existsSync(join(WORKSPACE, path)) && statSync(join(WORKSPACE, path)).isFile()).sort().join("\n") + "\n");
const born = spawnSync("bun", [`${T}/mkenv.ts`, closureFile, id], {encoding: "utf8", cwd: WORKSPACE});
if (born.status !== 0) throw new Error(`mkenv failed: ${born.stderr.slice(0, 400)}`);
const env = {...JSON.parse(born.stdout)};
const plan = {tag, id, cwd, command, entries: entries.map((e) => e.replace(WORKSPACE + "/", "")), declared, seeded, inertCandidates: inert, ownOutputs: [...own], dependencyOutputs: [...dependencyOutputs], root: row.root};
writeFileSync(`${G}/reports/${tag}.plan.json`, JSON.stringify(plan, null, 1));
if (dry) { console.log(JSON.stringify({...plan, inertCandidates: inert.length, ownOutputs: own.size, dependencyOutputs: dependencyOutputs.size, command: command.join(" ").slice(0, 200)})); process.exit(0); }

const allowedList = readFileSync(allowFile, "utf8").split("\n").filter(Boolean);
const args = ["--language", "en", "--root", WORKSPACE, "--allow-list", allowFile, "--allow-tree", `${C}/oracle2-g-tools`, "--allow-tree", `${C}/undeclared-g-tools`, "--allow-tree", `${C}/🗑️generated/oracle2-g`, "--allow-tree", `${R}/🔨️modules/🚀️launcher`, "--cwd", cwd, "--rounds", flag("rounds", "100"), "--timeout", flag("timeout", "1500"), "--backend", flag("backend", "auto"), "--compare", "exit", "--max-profiles", flag("max-profiles", "4"), "--out", `${G}/reports/${tag}.json`];
for (const tree of trees) if (existsSync(join(WORKSPACE, tree))) args.push("--allow-tree", tree);
for (const [key, value] of Object.entries(env)) args.push("--env", `${key}=${value}`);
args.push("--", ...command);
const run = spawnSync("nice", ["-n", "10", "bun", CLI, ...args], {cwd: WORKSPACE, encoding: "utf8", maxBuffer: 32 * 1024 * 1024});
writeFileSync(`${G}/reports/${tag}.log`, (run.stdout ?? "") + (run.stderr ?? ""));
const report = JSON.parse(readFileSync(`${G}/reports/${tag}.json`, "utf8"));
console.log(JSON.stringify({tag, id, exit: run.status, declared, learned: report.learned.length, passed: report.passed, rounds: report.rounds.length, seconds: report.rounds.reduce((sum, r) => sum + r.seconds, 0)}));
