import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { componentFileSha256 } from "./exact-component-input.mjs";

const raw = process.env.FEM_ACCEPT_COMPONENT ?? "G:/t/cwfg/target/wasm32-wasip2/prototype/semio_hub_fem_component.wasm";
const previous = process.argv[4] ?? "bf2c2e002b2a29403e3a7d06c8665499d8103d90e4462dbccf09a9cdec39d939";
assert.match(previous,/^[0-9a-f]{64}$/u);
const output = new URL("./🗑️generated/", import.meta.url);
const buildLeaf = process.argv[2] ?? "fem-browser-current-local-build.log";
assert.match(buildLeaf, /^[a-z0-9-]+[.]log$/u);
const buildLog = new URL(buildLeaf, output);
const earliest = Date.parse(process.argv[3] ?? "2026-12-03T11:14:36Z");
assert.ok(Number.isFinite(earliest), "The build start must be an ISO timestamp");
const emitter = "C:/t/desc/release/semio-plugin-describe.exe";
const emitterSha = "7dd7e90af4286ccfda6ef3b7897e9e50f2691eb4d1ff9d5f01ea363f62662714";
const deadline = performance.now() + 6 * 60 * 60 * 1000;

async function linkedComponent() {
  while (performance.now() < deadline) {
    const log = Bun.file(buildLog);
    if (await log.exists()) {
      const header = await log.slice(0, 2).bytes();
      const utf16 = header[0] === 255 && header[1] === 254;
      const start = Math.max(0, log.size - 262144);
      const tail = new TextDecoder(utf16 ? "utf-16le" : "utf-8").decode(
        await log.slice(utf16 ? start - (start % 2) : start).bytes(),
      );
      assert.ok(!/^error\[E\d{4}\]: |^error: (?:could not compile |cannot update the lock file |failed to (?:parse|resolve|download|load|read|run|select|build)|process didn't exit successfully:)|^could not compile /m.test(tail), "The current FEM Cargo run reported a compiler error");
      if (/^\s*Finished .prototype. profile\b/m.test(tail)) {
        const candidate = Bun.file(raw);
        if (await candidate.exists() && candidate.lastModified >= earliest) {
          const sha = await componentFileSha256(raw);
          assert.notEqual(sha, previous, "The Cargo result still names the previous FEM component");
          return sha;
        }
      }
    }
    await Bun.sleep(10000);
  }
  throw Error("No newly linked local FEM component was verified within the watch deadline");
}

const digest = await linkedComponent();
assert.equal(await componentFileSha256(emitter), emitterSha, "The pinned local descriptor emitter changed");
const stage = "fem-warm-" + digest.slice(0, 10);
const runner = fileURLToPath(new URL("./fem-run-local-browser.mjs", import.meta.url));
const env = { ...process.env, FEM_DESCRIPTOR_EMITTER: emitter, FEM_DESCRIPTOR_EMITTER_SHA256: emitterSha, FEM_REACT_UPSTREAM_PORT: process.env.FEM_REACT_UPSTREAM_PORT ?? "6187" };
const checks = [];
const scopes = process.env.FEM_ACCEPT_INDEXED_MODES_ONLY === "1" ? ["stage-check", "react-indexed-modes-existing"] :
  process.env.FEM_ACCEPT_CURRENT_REACT === "1" ? ["stage-check", "react-palette-existing", "react-recovery-existing", "react-geometry-existing"] :
  process.env.FEM_ACCEPT_PALETTE_ONLY === "1" ? ["stage-check", "react-palette-existing"] :
  process.env.FEM_ACCEPT_ROLE_SWITCH_ONLY === "1" ? ["stage-check", "react-role-switch-existing"] :
  process.env.FEM_ACCEPT_HISTORY_ONLY === "1" ? ["stage-check", "react-history-existing"] : ["stage-check", "react-recovery-existing", "react-geometry-existing"];
for (const scope of scopes) {
  const execution = Bun.spawn([process.execPath, runner, raw, digest, stage, scope], {
    env, stdin: "ignore", stdout: "inherit", stderr: "inherit",
  });
  const result = await execution.exited;
  checks.push({ scope, result });
  if (scope === "stage-check" && result !== 0) break;
}
const evidenceLeaf = process.argv[5] ?? "fem-warm-react-results.json";
assert.match(evidenceLeaf, /^[a-z0-9-]+[.]json$/u);
await Bun.write(new URL(evidenceLeaf, output), JSON.stringify({ digest, stage, checks }, null, 2));
assert.ok(checks.length === scopes.length && checks.every(check => check.result === 0), "Local FEM acceptance did not pass");
