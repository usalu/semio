import { execFile, spawn } from "node:child_process";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { machinePathV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

const script = fileURLToPath(import.meta.url);
const ticket = dirname(script);
const manifest = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/Cargo.toml");
const iconName = resolve("🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🪪️icon-name/🦀️.rs");
const gatewayJobs = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/💡️inference/💼️jobs/🦀️.rs");
const observer = join(ticket, "native-gis-mcp-publication.mjs");
const execute = promisify(execFile);
const catalog = resolve("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const probe = join(ticket, "verify-native-gis-mcp-catalog.mjs");
const workspace = join(ticket, "🗑️generated");
const intervalMilliseconds = 20_000;

export async function readNativeGisPublicationOnce(run = execute) {
  try {
    const { stdout } = await run(process.execPath, ["--experimental-transform-types", observer, machinePathV1(process.cwd(), ".cache", "b", "r", "m"), manifest, iconName, gatewayJobs], {
      timeout: 4500, killSignal: "SIGKILL", maxBuffer: 128 * 1024,
    });
    if (!stdout.trim()) return null;
    const value = JSON.parse(stdout);
    if (value?.kind !== "current-mcp-publication" || !Number.isSafeInteger(value.builtAtMs) || value.builtAtMs < 0 ||
        typeof value.receipt !== "string" || !isAbsolute(value.receipt)) {
      throw new Error("Invalid native GIS publication observation");
    }
    return value;
  } catch (error) {
    if (error.killed) return null;
    throw error;
  }
}

async function main() {
  if (process.argv[2] === "--read-receipt") {
    const publication = await readNativeGisPublicationOnce();
    if (publication) console.log(JSON.stringify(publication));
    return;
  }
  for (;;) {
    let publication;
    try {
      publication = await readNativeGisPublicationOnce();
    } catch (error) {
      console.error(JSON.stringify({ event: "native-publication-observation-failed", message: error.message }));
    }
    if (publication) {
      const { builtAtMs, receipt } = publication;
      console.log(JSON.stringify({ event: "native-publication-observed", builtAtMs, receipt: relative(process.cwd(), receipt) }));
      const attempt = spawn("repo", ["tools", "exec", "--light", "node", "--", probe, workspace, catalog, "--smoke"], {
        stdio: ["ignore", "inherit", "inherit"],
      });
      process.exitCode = await new Promise((resolve, reject) => {
        attempt.once("error", reject);
        attempt.once("close", code => resolve(code ?? 1));
      });
      return;
    }
    await pause(intervalMilliseconds);
  }
}

if (process.argv[1] && resolve(process.argv[1]) === script) await main();
