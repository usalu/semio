import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { totalmem } from "node:os";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [scheduler, rustc] = process.argv.slice(2).map((path) => resolve(path));
const root = mkdtempSync(join(dirname(import.meta.path), "🗑️generated", "sb-"));
const source = join(root, "p.rs");
const name = "semio_hub_remodel_component";
const args = [
  source, "--crate-name", name, "--edition=2021", "--crate-type=cdylib", "--target=wasm32-wasip2",
  "--emit=dep-info,link", "-Clto=thin", "-Copt-level=s", "-Ccodegen-units=16", "-Clink-arg=--threads=1",
  "-Zno-parallel-backend", "--error-format=json", "--json=artifacts",
];
const original = join(root, "plain");
mkdirSync(original);
writeFileSync(source, '#[no_mangle] pub extern "C" fn add(x: u32) -> u32 { x + 1 }\n');
const began = performance.now();
const build = Bun.spawn([rustc, ...args, "--out-dir", original], { stdout: "ignore", stderr: "pipe" });
const baselineDiagnostics = await new Response(build.stderr).text();
if (await build.exited !== 0) throw Error(baselineDiagnostics);
const usage = build.resourceUsage();
if (!usage) throw Error("ordinary compiler usage was unavailable");
const expected = readFileSync(join(original, name + ".wasm"));
const { startAdmissionBrokerV1, unitKeyV1 } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts")).href);
const key = unitKeyV1({ package: "semio-hub-remodel-component", crate: name, target: "wasm32-wasip2", crateTypes: ["cdylib"], codegenUnits: 16, lto: "thin" }, "prototype");
const wallMs = Math.ceil(performance.now() - began);
const observed = { v: 1 as const, key, peakRssBytes: usage.maxRSS, peakChargedBytes: usage.maxRSS, pressured: false, outputBytes: expected.length, wallMs, cpuMs: Number(usage.cpuTime.total / 1000n), remainingMs: wallMs, atMs: Date.now() };
const broker = await startAdmissionBrokerV1({ physicalBytes: totalmem(), history: new Map([[key, [observed]]]), cancels: async () => [], log: console.log });
try {
  for (const phase of ["direct", "response", "failure"]) {
    const output = join(root, phase);
    const failed = phase === "failure";
    mkdirSync(output);
    const originalIntermediate = join(output, name + ".rlink");
    writeFileSync(originalIntermediate, "unowned");
    const arguments_ = [...args, "--out-dir", output];
    if (failed) arguments_.push("-Clink-arg=--invalid-split-test-option");
    const response = join(root, "rustc.rsp");
    if (phase === "response") writeFileSync(response, arguments_.join("\n"));
    broker.registerPass({ id: phase, profile: "prototype", target: "wasm32-wasip2" });
    const child = spawn(scheduler, [rustc, ...(phase === "response" ? ["@" + response] : arguments_)], {
      env: { ...process.env, CARGO_PKG_NAME: "semio-hub-remodel-component", SEMIO_BUILD_BROKER: broker.endpoint, SEMIO_BUILD_PASS: phase, SEMIO_COMPILER_PARALLELISM: "1" },
      stdio: ["ignore", "ignore", "pipe"],
    });
    let diagnostics = "", sawPrivate = false;
    child.stderr.on("data", (chunk) => { diagnostics += chunk; });
    const poll = setInterval(() => { sawPrivate ||= readdirSync(output).some((entry) => entry.startsWith("sl-")); }, 8);
    const status = await new Promise<number | null>((accept, reject) => {
      child.once("error", reject);
      child.once("close", accept);
    }).finally(() => clearInterval(poll));
    const units = broker.units().filter((unit) => unit.pass === phase);
    if (!sawPrivate || units.length !== 1 || status !== (failed ? 1 : 0) || units[0].exit !== status) {
      throw Error(JSON.stringify({ phase, status, units, sawPrivate, diagnostics }));
    }
    if (readdirSync(output).some((entry) => entry.startsWith("sl-")) || readFileSync(originalIntermediate, "utf8") !== "unowned") throw Error("attempt output custody");
    const component = join(output, name + ".wasm");
    if (failed ? existsSync(component) || !diagnostics.includes("invalid-split-test-option") : !readFileSync(component).equals(expected)) throw Error(phase + " output differs");
    console.log(JSON.stringify({ phase, status, records: units.length, bytes: failed ? 0 : expected.length }));
  }
} finally {
  await broker.close();
}
