/** 🎞️ Imports the verified Playbook download when the managed Shooting listener is ready. */
import assert from "node:assert/strict";
import { readFileSync, statSync } from "node:fs";
import { spawn } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";

const ticket = dirname(fileURLToPath(import.meta.url));
const out = join(ticket, "🗑️generated");
const [shootingOwner, formsWatcher, launcher] = process.argv.slice(2);
assert.match(shootingOwner, /^[1-9][0-9]*$/u);
assert.match(formsWatcher, /^[1-9][0-9]*$/u);
const fixture = join(out, "playbook-certified-preview.glb");
const formsLog = join(out, "forms-certified-glb-replay.log");
const wgpuLog = join(out, "projection-wgpu.log");

function acceptedDownload() {
  let text;
  try {
    text = readFileSync(formsLog, "utf8");
  } catch (error) {
    if (error.code === "ENOENT") return false;
    throw error;
  }
  return text.split("\n").slice(0, -1).some(line => {
    if (!line.startsWith('{"path":')) return false;
    const record = JSON.parse(line);
    return record.path === fixture && record.cancelled === true && record.edges > 0 &&
      record.meshes > 0 && statSync(fixture).size === record.bytes;
  });
}

let origin, accepted;
while (!origin || !accepted) {
  origin ??= /WGPU browser ready: (https?:\/\/[^\s]+)/u.exec(readFileSync(wgpuLog, "utf8"))?.[1];
  process.kill(Number(shootingOwner), 0);
  accepted ||= acceptedDownload();
  if (!accepted) {
    try {
      process.kill(Number(formsWatcher), 0);
    } catch (error) {
      throw new Error("Forms replay exited without a verified Playbook download", { cause: error });
    }
  }
  if (!origin || !accepted) await delay(2500);
}

const child = spawn(launcher, ["--language=en", "tools", "exec", "--light", "bun", "--",
  join(ticket, "browser-occlusion-probe.mjs")], {
  env: { ...process.env, SEMIO_PROBE_URL: origin, SEMIO_OCCLUSION_RENDERER: "wgpu", SEMIO_OCCLUSION_GLB: fixture },
  stdio: "inherit",
});
process.exitCode = await new Promise((resolve, reject) => {
  child.once("error", reject);
  child.once("close", status => resolve(status ?? 1));
});
