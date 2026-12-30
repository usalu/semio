import assert from "node:assert/strict";
import { closeSync, openSync, renameSync } from "node:fs";
import { mkdir, readFile } from "node:fs/promises";
import { relative } from "node:path";
import { fileURLToPath } from "node:url";
import { nativeReleaseReceiptStateV1, nativeRunIdV1, registryProducerStateV1 } from "./ordered-browser-release";
import { browserProducerArgumentsV1, readBrowserProducerV1 } from "./browser-descriptor-proof";

const workspace = new URL("../../../../../../../", import.meta.url);
const cwd = fileURLToPath(workspace);
const native = process.argv.find(arg => arg.startsWith("--after-native-run="))?.slice("--after-native-run=".length);
const snapshot = process.argv.find(arg => arg.startsWith("--snapshot-root="))?.slice("--snapshot-root=".length);
const registry = process.argv.find(arg => arg.startsWith("--registry-run="))?.slice("--registry-run=".length);
assert.equal(native, nativeRunIdV1, "The exact observed native run is required");
assert(process.argv.slice(2).every(arg => arg === "--browser" || arg === "--registered" || arg === "--after-native-run=" + native || registry && arg === "--registry-run=" + registry || snapshot && arg === "--snapshot-root=" + snapshot), "Unexpected ordered release argument");
if (snapshot) { assert(process.argv.includes("--registered"), "Retained snapshot requires registered mode"); browserProducerArgumentsV1(true, snapshot); }
if (registry) assert.match(registry, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);

async function receipt(id: string) {
  return JSON.parse(await readFile(new URL(".cache/f/runs/" + id + "/run.json", workspace), "utf8"));
}

for (;;) {
  const state = nativeReleaseReceiptStateV1(await receipt(native));
  assert.notEqual(state, "invalid", "Native receipt identity or terminal state is invalid");
  if (state === "settled") break;
  console.log("Waiting for native run " + native);
  await Bun.sleep(30_000);
}
if (registry) for (;;) {
  const run = await receipt(registry);
  const state = registryProducerStateV1(registry, run);
  assert.notEqual(state, "invalid", "Registry receipt identity or terminal state is invalid");
  if (state === "settled") break;
  console.log("Waiting for registry run " + registry);
  await Bun.sleep(30_000);
}

const path = "./" + relative(cwd, fileURLToPath(new URL("browser-descriptor-producer.ts", import.meta.url))).replaceAll("\\", "/");
const env = { ...process.env };
for (const key of ["SEMIO_OWNED_SESSION_TOKEN", "SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TOOL_RUN"]) delete env[key];
const producer = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", path, ...(process.argv.includes("--registered") ? ["--registered"] : []), ...(snapshot ? ["--snapshot-root=" + snapshot] : [])], { cwd, env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
const ids = new Set<string>();
async function relay(stream: ReadableStream<Uint8Array>, output: typeof process.stdout) {
  const decoder = new TextDecoder();
  let pending = "";
  for await (const chunk of stream) {
    const text = decoder.decode(chunk, { stream: true });
    output.write(text);
    pending += text;
    const lines = pending.split(/\r?\n/u);
    pending = lines.pop()!.slice(-2048);
    for (const line of lines) {
      const id = /^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+):/u.exec(line)?.[1];
      if (id && Number(id.split("-")[1]) === producer.pid) ids.add(id);
    }
  }
}
await Promise.all([relay(producer.stdout, process.stdout), relay(producer.stderr, process.stderr)]);
assert.equal(await producer.exited, 0, "Browser descriptor launcher failed");
assert.equal(ids.size, 1, "Expected one managed browser launcher receipt");
const browserRun = [...ids][0]!;
await readBrowserProducerV1(browserRun, snapshot);

await mkdir(new URL("🗑️generated/", import.meta.url), { recursive: true });
const log = new URL("🗑️generated/follow-on-descriptor-ordered.log", import.meta.url);
if (await Bun.file(log).exists()) renameSync(log, new URL("🗑️generated/follow-on-descriptor-ordered-" + Date.now() + ".log", import.meta.url));
const fd = openSync(log, "wx");
let follower: ReturnType<typeof Bun.spawn>;
try {
  follower = Bun.spawn(["repo", fileURLToPath(new URL("verify-release-publication.ts", import.meta.url)), "--browser-run=" + browserRun, "--language=en"], { cwd, stdin: "ignore", stdout: fd, stderr: fd });
} finally { closeSync(fd); }
console.log("Running descriptor follow-on for " + browserRun + " in " + fileURLToPath(log));
assert.equal(await follower.exited, 0, "Descriptor follow-on failed");
const live = Bun.spawn(["repo", fileURLToPath(new URL("verify-live-hub-after-publication.ts", import.meta.url)), "--browser-run=" + browserRun, "--follow-on-log=follow-on-descriptor-ordered.log", ...(registry ? ["--registry-run=" + registry] : []), "--language=en"], { cwd, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
assert.equal(await live.exited, 0, "Live Hub release gate failed");
