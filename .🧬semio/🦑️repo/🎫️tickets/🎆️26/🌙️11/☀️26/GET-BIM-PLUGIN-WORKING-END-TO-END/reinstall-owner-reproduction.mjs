import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {stripTypeScriptTypes} from "node:module";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";
import {runInNewContext} from "node:vm";

let root = dirname(fileURLToPath(import.meta.url));
while (root !== dirname(root)) {
  try { await readFile(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json")); break; } catch { root = dirname(root); }
}
const base = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission");
const watchdog = join(root, "🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog");
const [source, policyText, guardSource, schemaText] = await Promise.all([
  readFile(join(base, "🔁️reinstall/🦀️.rs"), "utf8"),
  readFile(join(base, "🧬️schema/🔁️reinstall.json"), "utf8"),
  readFile(join(watchdog, "🟦️.ts"), "utf8"),
  readFile(join(watchdog, "🧬️schema/🔣️.json"), "utf8"),
]);
const command = source.match(/fn background_command\(binary: &Path\) -> Command \{([\s\S]*?)\n\}/)?.[1];
assert.ok(command && command.includes("strip_caller_build(&mut command);"));
assert.ok(!command.includes("env_remove"), "recheck the source when the background command changes");
const policy = JSON.parse(policyText);
const guardPolicy = JSON.parse(schemaText).definitions.Policy.const;
assert.equal(guardPolicy.ownerEnvironment, "SEMIO_SCRIPT_PROCESS_OWNER");
const begin = guardSource.indexOf("export const SCRIPT_PROCESS_OWNER_ENV_V1");
const end = guardSource.indexOf("\nlet admissionWaitDepth", begin);
assert.ok(begin >= 0 && end > begin);
const guard = stripTypeScriptTypes(guardSource.slice(begin, end), {mode: "strip"}).replaceAll("export ", "");
let timer;
const sandbox = {policy: guardPolicy, process: {pid: 9001, ppid: 9000, env: {}}, processPidExistsV1: () => false, setInterval: fn => (timer = fn, {unref() {}}), clearInterval() {}};
runInNewContext(guard + "\nglobalThis.guard = {readScriptProcessOwnerV1, startScriptProcessOwnerWatchV1};", sandbox);
const caller = {SEMIO_SCRIPT_PROCESS_OWNER: "28389", SEMIO_SCRIPT_PROCESS_INVOCATION: '{"deadlineEpochMilliseconds":1}', SEMIO_BUILD_MODE: "prototype", SEMIO_TASK_CONFIGURATION: "prototype"};
const inherited = {...caller};
for (const name of policy.callerBuildEnvironment) delete inherited[name];
assert.equal(sandbox.guard.readScriptProcessOwnerV1(inherited), 28389);
const lost = [];
sandbox.guard.startScriptProcessOwnerWatchV1({environment: inherited, alive: () => false, parent: () => 9000, onLost: owner => lost.push(owner)});
timer();
assert.deepEqual(lost, [28389]);
const independent = {...inherited};
delete independent.SEMIO_SCRIPT_PROCESS_OWNER;
delete independent.SEMIO_SCRIPT_PROCESS_INVOCATION;
assert.equal(sandbox.guard.readScriptProcessOwnerV1(independent), null);
assert.equal(independent.SEMIO_SCRIPT_PROCESS_INVOCATION, undefined);
console.log("current inherited dead owner cancels; independent flight has no inherited owner or invocation deadline");
