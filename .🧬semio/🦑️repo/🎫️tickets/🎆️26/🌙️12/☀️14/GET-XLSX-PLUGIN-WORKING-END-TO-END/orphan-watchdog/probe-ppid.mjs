import { spawn } from "node:child_process";
import { appendFileSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [, self, role, log, variant] = process.argv;
const note = line => appendFileSync(log, line + "\n");
const thread = `import { workerData } from "node:worker_threads"; import { appendFileSync } from "node:fs";
const note = line => appendFileSync(workerData.log, line + "\\n");
note("thread started ppid=" + process.ppid);
let n = 0; setInterval(() => { let gone = ""; try { process.kill(workerData.parentPid, 0); gone = "alive"; } catch (e) { gone = e.code; } note("thread ppid=" + process.ppid + " parent=" + gone); if (++n === 8) process.kill(process.pid, "SIGKILL"); }, 500);`;
const watch = () => new Worker(URL.createObjectURL(new Blob([thread], { type: "text/javascript" })), { workerData: { parentPid: process.ppid, log } }).unref();

if (role === "child") {
  note("child main ppid=" + process.ppid + " variant=" + variant);
  watch();
  if (variant === "busy-now") { const end = Date.now() + 5000; while (Date.now() < end); }
  else await Bun.sleep(1500);
  note("main after ppid=" + process.ppid);
  const end = Date.now() + 5000; while (Date.now() < end);
  note("main done");
  process.exit(0);
} else if (role === "parent") {
  spawn(process.execPath, [self, "child", log, variant], { stdio: ["ignore", "ignore", (await import("node:fs")).openSync(log, "a")] });
  setInterval(() => {}, 1000);
} else {
  for (const name of ["idle", "busy-now"]) {
    const file = join(tmpdir(), `semio-ppid-probe-${name}-${process.pid}.log`);
    writeFileSync(file, "");
    const parent = spawn(process.execPath, [self, "parent", file, name], { stdio: "ignore" });
    await Bun.sleep(1000);
    parent.kill("SIGKILL");
    appendFileSync(file, "--- parent killed\n");
    await Bun.sleep(7000);
    console.log(`== ${name} (bun ${Bun.version})\n${readFileSync(file, "utf8")}`);
    rmSync(file);
  }
}
