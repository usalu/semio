/** ✂️ Dispatches one Forms release prerequisite or native check after publication of a fresh replica cut. */
import { spawn } from "node:child_process";
import { readFile } from "node:fs/promises";
import { relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [target = "descriptor", worker = target === "component" ? "g1-m21" : "any", ...extra] = process.argv.slice(2);
if (extra.length || !/^(?:any|g1-m[0-9]{2})$/u.test(worker)) throw new Error("Specify an optional fleet worker origin or any.");
const output = relative(process.cwd(), fileURLToPath(new URL("./🗑️generated/fleet-forms-current", import.meta.url)));
const operations = {
  descriptor: ["--headroom=2072", "run", "@semio-tech/os-plugin-describe-rs:release-tool", "--configuration=release", "--exclude-dependencies"],
  "node-graph": ["run", "@semio-tech/framework-os-node-graph-rs:wasm", "--configuration=release", "--exclude-dependencies"],
  component: ["cargo", "build", "--configuration=release", "--target=wasm32-wasip2", "--packages=semio-hub-forms-component", "🌎️hub", `--output=${output}`],
  check: ["cargo", "check", "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms"],
};
if (!Object.hasOwn(operations, target)) throw new Error("Specify descriptor, node-graph, component, or check.");
const operation = operations[target];
const deadline = Date.now() + 8 * 60_000;
let reportAt = 0;
while (Date.now() < deadline) {
  const cut = await readFile(".cache/f/replica-cut.json", "utf8").then(JSON.parse).catch(() => undefined);
  const age = Date.now() - (cut?.wallMs ?? 0);
  if (cut?.version === 1 && cut.origin === "g1-m22" && age >= 0 && age < 10_000) {
    console.log(`Replica cut is ${age} ms old. Dispatching Forms ${target}.`);
    const outcome = await new Promise(resolve => {
      const job = spawn("repo", [
        "fleet", "run", `--on=${worker}`, "--platform=darwin-arm64", "--seconds=1200", ...operation,
      ], { stdio: "inherit" });
      job.once("error", error => { console.error(error.message); resolve(1); });
      job.once("exit", (code, signal) => resolve(code ?? (signal === "SIGINT" ? 130 : 1)));
    });
    process.exitCode = outcome;
    break;
  }
  if (Date.now() >= reportAt) {
    console.log(cut ? `Waiting for replica cut publication (current age ${Math.round(age / 1_000)} s).` : "Waiting for replica cut publication.");
    reportAt = Date.now() + 30_000;
  }
  await delay(2_000);
}
if (process.exitCode === undefined) {
  console.log("The replica did not publish a fresh cut within the dispatch window.");
  process.exitCode = 2;
}
