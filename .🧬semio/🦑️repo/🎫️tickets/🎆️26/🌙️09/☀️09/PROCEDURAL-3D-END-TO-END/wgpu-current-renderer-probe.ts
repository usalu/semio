/** 🧊️ Waits for the already running renderer build, stages its bindings, and verifies real generation. */
import { createReadStream } from "node:fs";
import { mkdtemp, readFile, rename, rm, stat } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const log = resolve(process.argv[3] ?? join(generated, "wgpu-renderer-current-build.log"));
const wasm = resolve(process.argv[2] ?? ".cache/b/r/m/u/l/p31a318/t-ce555540/wasm32-unknown-unknown/prototype/semio_renderer_wgpu_component.wasm");
const bindgen = join(generated, "wgpu-bindgen-tool", process.platform === "win32" ? "wasm-bindgen.exe" : "wasm-bindgen");
const bindings = join(generated, "wgpu-current-bindings");
const origin = process.env.SEMIO_PROBE_ORIGIN ?? "http://127.0.0.1:6119";

async function run(args: string[], environment: NodeJS.ProcessEnv = {}): Promise<void> {
  const env = { ...process.env, ...environment };
  delete env.SEMIO_HOST_CAPACITY;
  const child = Bun.spawn(["repo", ...args], { env, stdout: "inherit", stderr: "inherit" });
  const interrupted = () => { child.kill("SIGINT"); };
  process.once("SIGINT", interrupted);
  try {
    const status = await child.exited;
    if (status) throw Error(`Repository command exited ${status}`);
  } finally { process.removeListener("SIGINT", interrupted); }
}

if (!process.argv.includes("--verify-only")) {
  console.log("Waiting for the existing current renderer build", wasm);
  for (;;) {
    const output = await readFile(log, "utf8");
    if (/^error: could not compile|^Cancelled \(SIG|^Internal error:/m.test(output)) {
      throw Error(`The existing renderer build reported a failure in ${log}`);
    }
    const linked = /Finished .*profile.* target\(s\)/.test(output);
    if (linked && (await stat(wasm).catch(() => undefined))?.isFile()) break;
    await Bun.sleep(10_000);
  }

  console.log("Generating browser bindings for the linked renderer");
  const preparing = await mkdtemp(join(generated, "wgpu-current-bindings-"));
  try {
    await run(["tools", "exec", "wasm-bindgen", "--", wasm, "--target", "web", "--no-typescript", "--out-name", "semio-renderer-wgpu-component", "--out-dir", preparing], { SEMIO_TOOL_WASM_BINDGEN: bindgen });
    await rename(preparing, bindings);
  } finally { await rm(preparing, { recursive: true, force: true }); }
}

for (const artifact of ["semio-renderer-wgpu-component.js", "semio-renderer-wgpu-component_bg.wasm"]) {
  const disk = createHash("sha256");
  for await (const chunk of createReadStream(join(bindings, artifact))) disk.update(chunk);
  const url = new URL(`/renderer-modules/wgpu/${artifact}`, origin);
  const response = await fetch(url, { signal: AbortSignal.timeout(30_000) });
  if (!response.ok || !response.body) throw Error(`Current WGPU route failed with HTTP ${response.status}`);
  const served = createHash("sha256");
  for await (const chunk of response.body) served.update(chunk);
  const digest = served.digest("hex");
  if (digest !== disk.digest("hex")) throw Error(`WGPU server bytes differ from the staged ${artifact}`);
  console.log(artifact, digest);
}

await run(["tools", "exec", "bun", "--", join(import.meta.dirname, "wgpu-component-wire-proof.mjs"), origin, "--require-current"]);
await run(["tools", "exec", "bun", "--", join(import.meta.dirname, "🐍️wgpu-add-generation-probe.mjs")], {
  SEMIO_PROBE_ORIGIN: origin,
  SEMIO_PROBE_DIAGNOSTICS: "1",
  SEMIO_PROBE_OUT: process.env.SEMIO_PROBE_GENERATION_OUT ?? "wgpu-current-generation",
  SEMIO_PROBE_SETTLE: "60",
  SEMIO_PROBE_AFTER: "150",
});
await run(["tools", "exec", "bun", "--", join(import.meta.dirname, "🐍️wgpu-example-matrix-probe.mjs")], {
  SEMIO_PROBE_ORIGIN: origin,
  SEMIO_PROBE_OUT: process.env.SEMIO_PROBE_GEOMETRY_OUT ?? "wgpu-current-geometry",
  SEMIO_PROBE_EXAMPLES: "hexagonal-mushroom-column,rectangle-wire-preview",
  SEMIO_PROBE_LANES: "edit,viewer",
  SEMIO_PROBE_BUDGET: "100",
});
