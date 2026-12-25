/** ♻️ Clones the outputs of a Cargo release stage the Flow copy already finished, when its real inputs are identical here: `site-reuse.ts <stage> <receipt folder> <target> [crate folder] [extra input path…]`; exits 0 when cloned, 3 when the stage must run. It never removes or replaces an output. */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { differences } from "./site-closure.ts";

const APP = process.env.APP ?? "/private/tmp/claude-501/formsapp", FROM = process.env.FROM ?? "/private/tmp/claude-501/flowapp";
const [stage, folder, target, crate = folder, ...extra] = process.argv.slice(2);
if (!stage || !folder || !target || !crate) throw Error("site-reuse.ts <stage> <receipt folder> <target> [crate folder] [extra input path…]");
const refuse = (reason: string): never => { console.log(`${stage}: build (${reason})`); process.exit(3); };

const flowLog = join(import.meta.dir, "../../../🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/🗑️generated/site", `${stage}.log`);
const check = process.env.CHECK_ONLY === "1";
if (!check && !(existsSync(flowLog) && /\nEXIT 0 [^\n]*\n?$/u.test(readFileSync(flowLog, "utf8")))) refuse("the Flow copy has not finished it");
/** 🩹️ The declared differences that do not reach a stage's output, each pinned to both contents. */
const exceptions = [{
  stages: ["graph-wasm"],
  path: "🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧬️schema/🧩️block-list/🦀️.rs",
  here: "66d2bed4843aeba9aad4769d413f150cc0f84763acfc1ede15f85eebc7b05177",
  there: "f2186d19537d166d06e1c01890a7224efc6eb663f27da7b09c063c3f7c14b949",
  reason: "only BLOCK_LIST_COMMANDS gains \"clipboard\", and the node graph uses no block lists; describe-tool is not excused, its publication names the Flow workspace and would be rebuilt anyway",
}];
const digest = (root: string, path: string): string => createHash("sha256").update(readFileSync(join(root, path))).digest("hex");
const excused = (line: string): boolean => exceptions.some(row => {
  const holds = row.stages.includes(stage) && line === `differs: ${row.path}` && digest(APP, row.path) === row.here && digest(FROM, row.path) === row.there;
  if (holds) console.log(`${stage}: accepted ${row.path}: ${row.reason}`);
  return holds;
});
/** ✂️ The lock entries of `copy-patches/5.patch`, which moves the history views of `semio-plugin-decl-views` into their own crate without changing them. */
const split = new Set(["lock only here: semio-plugin-decl-history-view", "lock only here: semio-plugin-decl-views", "lock only there: semio-plugin-decl-views"]);
const changed = (await differences(APP, FROM, crate)).filter(line => !excused(line) && !(["graph-wasm", "fonts"].includes(stage) && split.has(line)));
for (const path of extra) if (spawnSync("diff", ["-rq", "-x", "node_modules", "-x", ".🧾️store", "-x", ".DS_Store", join(APP, path), join(FROM, path)]).status !== 0) changed.push(`differs: ${path}`);
if (changed.length) { console.log(changed.join("\n")); refuse(`${changed.length} inputs differ, first: ${changed[0]}`); }
if (check) { console.log(`${stage}: inputs identical`); process.exit(3); }
const receipt = join(folder, ".🧾️store", `${target}.json`);
if (!existsSync(join(FROM, receipt))) refuse(`no receipt ${receipt}`);
const entries: { path: string; store?: string }[] = JSON.parse(readFileSync(join(FROM, receipt), "utf8")).entries;
const outputs = entries.filter(entry => !entry.store).map(entry => entry.path);
const same = (path: string): boolean => spawnSync("diff", ["-rq", join(FROM, path), join(APP, path)]).status === 0;
const other = outputs.find(path => existsSync(join(APP, path)) && !same(path));
if (other) refuse(`a different output is already present: ${other}`);
for (const path of [...outputs.filter(path => !existsSync(join(APP, path))), ...(outputs.length === entries.length ? [receipt] : [])]) {
  mkdirSync(dirname(join(APP, path)), { recursive: true });
  if (spawnSync("cp", ["-cR", join(FROM, path), join(APP, path)], { stdio: "inherit" }).status !== 0) throw Error(`clone failed: ${path}`);
}
console.log(`${stage}: cloned from the Flow copy`);
