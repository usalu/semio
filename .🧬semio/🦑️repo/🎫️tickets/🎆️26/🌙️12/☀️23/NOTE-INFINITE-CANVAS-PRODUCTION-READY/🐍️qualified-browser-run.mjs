import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const options = [["🐍️journeys.mjs", "--release"], ["🐍️browser-matrix.mjs"], ["🐍️cold-editor-transfer.mjs"]];
const index = Number(process.argv[2]);
if (process.argv.length !== 3 || !Number.isInteger(index) || !options[index]) throw new Error("expected browser step 0, 1 or 2");
const ticket = dirname(fileURLToPath(import.meta.url));
const lock = join(homedir(), "Library/Caches/semio/note-browser-turn"), queue = lock + ".queue";
mkdirSync(queue, { recursive: true });
const turn = join(queue, `3-${Math.floor(Date.now() / 1000)}-${process.pid}`);
writeFileSync(turn, "note-release-qualification", { flag: "wx" });
let owns = false;
function alive(pid) { try { process.kill(pid, 0); return true; } catch (error) { if (error.code === "ESRCH") return false; throw error; } }
try {
  for (;;) {
    for (const name of readdirSync(queue)) {
      const match = /-(\d+)$/u.exec(name);
      if (match && !alive(Number(match[1]))) rmSync(join(queue, name), { force: true });
    }
    const pidFile = join(lock, "pid");
    if (existsSync(pidFile)) {
      const pid = Number(readFileSync(pidFile, "utf8").trim());
      if (Number.isSafeInteger(pid) && pid > 0 && !alive(pid)) rmSync(lock, { recursive: true, force: true });
    }
    if (readdirSync(queue).sort()[0] === turn.slice(queue.length + 1)) {
      try { mkdirSync(lock); owns = true; break; } catch (error) { if (error.code !== "EEXIST") throw error; }
    }
    await new Promise(ok => setTimeout(ok, 1000));
  }
  writeFileSync(join(lock, "pid"), String(process.pid));
  writeFileSync(join(lock, "name"), "note-release-qualification");
  rmSync(turn, { force: true });
  const [name, ...args] = options[index];
  await new Promise((ok, fail) => {
    const child = spawn(process.platform === "win32" ? "repo.exe" : "repo", ["tools", "exec", "--light", "node", "--", join(ticket, name), ...args], { cwd: process.cwd(), env: process.env, stdio: "inherit" });
    child.once("error", fail);
    child.once("exit", (code, signal) => code === 0 ? ok() : fail(new Error(`browser step failed: ${signal ?? code}`)));
  });
} finally {
  rmSync(turn, { force: true });
  if (owns) rmSync(lock, { recursive: true, force: true });
}
