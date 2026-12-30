/** 🔄 Reissues a timed-out release with the optimizer footprint included in the initial host grant. */
import { createHash } from "node:crypto";
import { createReadStream, createWriteStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { basename, join } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGunzip, createGzip } from "node:zlib";
import { holdCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const ticket = import.meta.dir;
const generated = join(ticket, "🗑️generated");
const snapshot = process.env.SEMIO_PLAYGROUND_SNAPSHOT_ROOT;
const workspace = process.env.SEMIO_PLAYGROUND_COPY;
if (!snapshot || !workspace) throw Error("supply the held source and pinned workspace");

if (process.argv.includes("--admitted")) {
  const log = join(generated, "playground", "component-build.log");
  const status = join(generated, "playground", "component-build.status");
  const [before, settled, previous, code] = await Promise.all([stat(log), stat(status), readFile(log, "utf8"), readFile(status, "utf8")]);
  if ((await stat(log)).mtimeMs !== before.mtimeMs || settled.mtimeMs < before.mtimeMs - 5000 || !/^[1-9]\d*$/u.test(code.trim()) ||
      !previous.includes(`source root ${snapshot} digest `) || !previous.includes("compiler provenance sealed") ||
      !previous.includes("native-build.component-pass.actual-supplementary-reservation-required")) {
    throw Error("the admitted optimizer retry requires the exact completed reservation refusal");
  }
  const archive = join(generated, "release-1226", "component-build-optimizer-timeout.log.gz");
  const restored = createHash("sha256");
  await pipeline(createReadStream(log), createGzip(), createWriteStream(archive, { flags: "wx" }));
  for await (const chunk of createReadStream(archive).pipe(createGunzip())) restored.update(chunk);
  if (restored.digest("hex") !== createHash("sha256").update(previous).digest("hex")) throw Error("could not preserve the previous build log");
  process.exitCode = await Bun.spawn(["sh", join(ticket, "🐍️playground-component.sh")], { stdout: "inherit", stderr: "inherit" }).exited;
} else {
  await holdCheckoutSnapshotV1(workspace, basename(snapshot));
  const diagnosticPid = process.env.SEMIO_DIAGNOSTIC_ADMISSION_PID;
  if (diagnosticPid) {
    const pid = Number(diagnosticPid);
    if (!Number.isSafeInteger(pid) || pid <= 1) throw Error("supply the diagnostic command process ID");
    console.log("Exact source generation held while the browser diagnostic finishes");
    for (;;) {
      try { process.kill(pid, 0); }
      catch (error) { if ((error as NodeJS.ErrnoException).code === "ESRCH") break; throw error; }
      await Bun.sleep(2000);
    }
  }
  console.log("Exact source generation held while the complete memory reservation queues");
  process.exitCode = await Bun.spawn([
    "repo", "capacity", "run", "--memory=6155", "--cpu=2", "--",
    "/usr/bin/lockf", "-k", join(generated, "remodel-turn.lock"),
    "/usr/bin/lockf", "-k", join(generated, "build.lock"),
    process.execPath, import.meta.path, "--admitted",
  ], { stdout: "inherit", stderr: "inherit" }).exited;
}
