import { lstatSync, realpathSync, rmSync, statfsSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { homedir } from "node:os";

const stage = realpathSync(process.argv[2]);
const shortId = createHash("sha256").update(stage).digest("hex").slice(0, 6);
const base = join(homedir(), ".lv/o/3f08");
const overlay = join(base, `st-agent-${shortId}`);
if (shortId !== "cb3bb4" || !lstatSync(overlay).isDirectory() || realpathSync(overlay) !== overlay) {
  throw new Error("The overlay does not match the observed metadata stage");
}
const terminal = JSON.parse(await Bun.file(".cache/f/runs/20261212T102217772Z-35112-ata2wo/run.json").text());
const child = JSON.parse(await Bun.file(".cache/f/runs/20261212T102652116Z-40614-njj4kt/run.json").text());
if (terminal.exitCode !== 0 || terminal.state !== "finished" || child.exitCode !== 0 ||
    !child.command.includes("metadata --format-version 1 --no-deps") || !child.command.includes(overlay)) {
  throw new Error("The recorded stage run has not terminated successfully");
}
const modulePath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
const { stageOverlayLockV1 } = await import(join(process.cwd(), modulePath));
const release = stageOverlayLockV1(overlay);
try {
  const handles = Bun.spawnSync(["/usr/sbin/lsof", "-nP", "-Fpn"], {stdout: "pipe", stderr: "pipe"});
  if (![0, 1].includes(handles.exitCode) || handles.stdout.toString().split("\n").some((line) => line.startsWith(`n${overlay}/`) || line === `n${overlay}`)) {
    throw new Error("Could not verify an unused overlay");
  }
  const mounts = Bun.spawnSync(["/sbin/mount"], {stdout: "pipe", stderr: "pipe"});
  if (mounts.exitCode !== 0 || mounts.stdout.toString().includes(` on ${overlay}`)) {
    throw new Error("Could not verify overlay mount boundaries");
  }
  const free = () => { const s = statfsSync(process.cwd()); return s.bavail * s.bsize; };
  const before = free();
  rmSync(overlay, {recursive: true, force: false});
  console.log(JSON.stringify({overlay, before, after: free()}));
} finally {
  release();
}
