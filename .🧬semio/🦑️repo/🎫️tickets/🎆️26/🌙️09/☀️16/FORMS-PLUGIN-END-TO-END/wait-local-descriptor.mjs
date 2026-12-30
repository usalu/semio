/** 🧰️ Retries the declared local descriptor after the current compiler lease or image pressure changes. */
import { execFile, spawn } from "node:child_process";
import { statfs } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const command = promisify(execFile);
const deadline = Date.now() + 30 * 60_000;
const image = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const waitingForLane = "qf3ff80";
const stage = fileURLToPath(new URL("site-stage.ts", import.meta.url));

while (Date.now() < deadline) {
  const [report, disk] = await Promise.all([
    command("repo", ["leases", "status", "--json"], { timeout: 10_000 }).then(({ stdout }) => JSON.parse(stdout)).catch(() => undefined),
    statfs(image).catch(() => undefined),
  ]);
  const released = Array.isArray(report?.holders) && !report.holders.some(holder => holder.resource.includes(waitingForLane));
  const free = disk && disk.bavail * disk.bsize / 1_073_741_824;
  if (released || free >= 8.3) {
    console.log("Retrying the declared Darwin descriptor target under normal admission.");
    process.exitCode = await new Promise(resolve => {
      const build = spawn("repo", [
        stage, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust",
        "./📜️script.ts", "release-tool", "--host-platform=darwin",
      ], { stdio: "inherit", env: { ...process.env, APP: process.cwd(), SEMIO_LANGUAGE: "en" } });
      build.once("error", error => { console.error(error.message); resolve(1); });
      build.once("exit", (code, signal) => resolve(code ?? (signal === "SIGINT" ? 130 : 1)));
    });
    break;
  }
  console.log(`Waiting for the local descriptor compiler lane (${free === undefined ? "image unmeasured" : `${free.toFixed(2)} GiB free`}).`);
  await delay(45_000);
}
if (process.exitCode === undefined) process.exitCode = 2;
