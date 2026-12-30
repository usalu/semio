import { spawn } from "node:child_process";
import { mkdir, readFile, realpath, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout } from "node:timers/promises";

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const [logName = "native-corrected-dec29.log", evidencePrefix = "native-corrected-cut"] = process.argv.slice(2);
if (!/^[a-z0-9-]+\.log$/.test(logName) || !/^[a-z0-9-]+$/.test(evidencePrefix)) throw new Error("Invalid cut evidence name");
const log = join(generated, logName);
const knownRejected = new Set([
  "726b34a9c9a1806862d90003e7e0478bde93d6ea1fe85d8107923510e2bad708",
  "1da92ba12605aacc6731b892ee4acffe7d91797343b102ccbc7d466fafaed27e",
  "0dfdfb18e5e26b6bbf0ba656b5fb76738bb1556fab4350a907dae60fe9c3530d",
  "5384c8eb15e13887f6190ab91ff951e2794886a22bc6be1ae8c62a8638ab5cef",
]);
const workspace = await realpath(process.cwd());
const abort = new AbortController();
process.once("SIGINT", () => abort.abort());
process.once("SIGTERM", () => abort.abort());
const stopAt = Date.now() + 75 * 60 * 1000;

async function frozenCut() {
  while (Date.now() < stopAt) {
    abort.signal.throwIfAborted();
    const text = await readFile(log, "utf8").catch(error => {
      if (error.code === "ENOENT") return "";
      throw error;
    });
    const match = /^\[snapshot\] source root (\/[^\r\n]+) digest ([0-9a-f]{64})$/m.exec(text);
    if (match) {
      const [, root, digest] = match;
      if (knownRejected.has(digest) || !(await realpath(root)).endsWith("/" + digest.slice(0, 12))) throw new Error("Unexpected native source cut");
      return { root, digest };
    }
    if (/Cancelled \(SIGINT\)|ended with exit code [1-9]/.test(text)) throw new Error("Native preparation ended before freezing source");
    await setTimeout(3000, undefined, { signal: abort.signal });
  }
  throw new Error("No native source cut appeared in the observation window");
}

function run(label, tool, args) {
  return new Promise((ok, fail) => {
    const child = spawn("repo", ["tools", "exec", "--light", tool, "--", ...args], {
      cwd: workspace,
      env: { ...process.env, SEMIO_LANGUAGE: "en" },
      stdio: ["ignore", "pipe", "pipe"],
      signal: abort.signal,
    });
    let text = "";
    child.stdout.on("data", chunk => { text += chunk; });
    child.stderr.on("data", chunk => { text += chunk; });
    child.once("error", fail);
    child.once("close", async (code) => {
      try {
        await writeFile(join(generated, evidencePrefix + "-" + label + ".log"), text);
        ok({ label, code });
      } catch (error) { fail(error); }
    });
  });
}

await mkdir(generated, { recursive: true });
const cut = await frozenCut();
await writeFile(join(generated, evidencePrefix + "-identity.json"), JSON.stringify(cut, null, 2) + "\n", { flag: "wx" });
console.log("Native source cut frozen", cut.digest);
const pathOf = name => "./" + relative(workspace, join(ticket, name));
const checks = await Promise.allSettled([
  run("ordinal-exports", "node", [pathOf("verify-sourcing-ordinal-exports.mjs"), cut.root]),
  run("mounted-work", "node", [pathOf("verify-mounted-sourcing-work-members.mjs"), cut.root]),
  run("kernel-capture-projection", "node", [pathOf("verify-kernel-capture-projection.mjs"), cut.root]),
  run("preflight-darwin", "bun", [pathOf("descriptor-source-preflight.mjs"), cut.root, "--budgets"]),
  run("preflight-wasm", "bun", [pathOf("descriptor-source-preflight.mjs"), cut.root, "--wasm", "--sourcing", "--budgets", "--excess-inputs"]),
  run("browser-link", "bun", [pathOf("inspect-sourcing-browser-link.ts"), join(generated, evidencePrefix + "-browser-link.json"), "✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing/🚀️entry/🟦️.ts", cut.root]),
]);
const evidence = { cut, checks: checks.map(item => item.status === "fulfilled" ? item.value : { error: String(item.reason) }) };
await writeFile(join(generated, evidencePrefix + "-static.json"), JSON.stringify(evidence, null, 2) + "\n", { flag: "wx" });
console.log(evidence);
process.exitCode = checks.every(item => item.status === "fulfilled" && item.value.code === 0) ? 0 : 1;
