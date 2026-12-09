import {expect, test} from "bun:test";
import {spawn} from "node:child_process";
import {once} from "node:events";
import {join} from "node:path";

const liveness = join(import.meta.dirname, "preview-liveness.ts");
const fixture = join(import.meta.dirname, "preview-liveness-fixture.ts");

async function run(block: boolean, lifetime: number) {
  const process_ = spawn(process.execPath, [fixture, ...(block ? ["block"] : [])], {stdio: ["ignore", "pipe", "inherit"]});
  let output = "";
  process_.stdout.on("data", chunk => { output += chunk; });
  const started = Date.now();
  const exit = once(process_, "exit");
  const timer = setTimeout(() => process_.kill("SIGTERM"), lifetime);
  const [code, signal] = await exit;
  clearTimeout(timer);
  const child = Number(/child (\d+)/.exec(output)?.[1]);
  let alive = true;
  try { process.kill(child, 0); } catch { alive = false; }
  if (alive) process.kill(child, "SIGKILL");
  return {code, signal, elapsed: Date.now() - started, alive};
}

test("a blocked event loop is killed with its children", async () => {
  const result = await run(true, 15000);
  expect(result.signal).toBe("SIGKILL");
  expect(result.elapsed).toBeLessThan(14000);
  expect(result.alive).toBe(false);
}, 30000);

test("a healthy server keeps running", async () => {
  const result = await run(false, 4000);
  expect(result.signal).toBe("SIGTERM");
  expect(result.elapsed).toBeGreaterThanOrEqual(3900);
}, 30000);
