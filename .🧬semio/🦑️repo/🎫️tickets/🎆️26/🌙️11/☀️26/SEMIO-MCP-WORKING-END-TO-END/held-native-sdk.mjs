import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, mkdtempSync, statSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";

const generated = join(import.meta.dirname, "🗑️generated");
mkdirSync(generated, { recursive: true });
const folder = mkdtempSync(join(generated, "native-cargo-"));
const environment = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_FLEET_GRAPH: "off" };
const lock = process.argv.includes("--refresh-path-lock") ? [] : ["--locked"];
const cargo = spawn("repo", ["--tool=semio", "cargo", "--store=isolated", "--configuration=prototype", "--parallelism=1", "--hold", `--capture=${join(folder, "capture.json")}`, "--", "build", ...lock, "-p", "semio-os-mcp", "--bin", "semio-os-mcp"], {
  env: environment, stdio: ["pipe", "pipe", "inherit"],
});
const interrupt = () => cargo.kill("SIGINT");
const terminate = () => cargo.kill("SIGTERM");
process.once("SIGINT", interrupt);
process.once("SIGTERM", terminate);
const exited = once(cargo, "exit");
let tested = false;
try {
  for await (const line of createInterface({ input: cargo.stdout })) {
    console.log(line);
    if (!line.startsWith("{")) continue;
    let hold;
    try { hold = JSON.parse(line); } catch { continue; }
    if (hold.reason !== "semio-cargo-held") continue;
    assert.equal(hold.status, 0, "Held Cargo compilation failed");
    const binary = join(hold.target, "debug", process.platform === "win32" ? "semio-os-mcp.exe" : "semio-os-mcp");
    assert(statSync(binary).isFile(), "The held build did not provide the native gateway");
    const checked = spawnSync("repo", ["tools", "exec", "--light", "node", "--", join(import.meta.dirname, "sdk-check.mjs"), "--surface"], {
      env: { ...environment, SEMIO_OS_MCP_BIN: binary, SEMIO_SDK_LAUNCHER_TIMEOUT_MS: "120000" }, stdio: "inherit", timeout: 240_000,
    });
    if (checked.error) throw checked.error;
    assert.equal(checked.status, 0, "Current-source SDK verification failed");
    tested = true;
    break;
  }
} finally {
  cargo.stdin.end();
  const [code, signal] = await exited;
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", terminate);
  if (signal === "SIGINT") process.exitCode = 130;
  else if (signal === "SIGTERM") process.exitCode = 143;
  else if (!tested || code !== 0) process.exitCode = code || 1;
}
