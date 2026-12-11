import { strict as assert } from "node:assert";
import { mkdirSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { runLifecycle } from "./retained-lifecycle.ts";
import { awaitManagedOwnerLine } from "./managed-owner-log.ts";

const workspace = process.cwd();
const args = process.argv.slice(2);
const generated = join(import.meta.dir, "🗑️generated");
const tools = ["tools", "exec", "--light", "bun", "--"];

if (args[0] === "--watch") {
  const [, attempt, parent] = args;
  assert.ok(attempt && /^[a-z0-9][a-z0-9-]{0,47}$/.test(attempt) && args.length === 3);
  const launcher = Number(parent);
  assert.ok(Number.isSafeInteger(launcher) && launcher > 1, "Managed WGPU launcher is required");
  const out = join(generated, attempt);
  const { systemAncestryV1 } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"));
  const { parseServiceSession } = await import(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🧾️session/🟦️.ts"));
  const birth = (pid: number) => systemAncestryV1(process.platform, pid, 32).find((row: { pid: number }) => row.pid === launcher)?.started;
  const started = birth(launcher);
  assert.ok(started, "Managed WGPU launcher is unavailable");
  const [, json] = await awaitManagedOwnerLine(join(out, "owner.log"), () => birth(launcher) === started, /^WGPU managed renderer: (.+)$/u, 6 * 60 * 60 * 1000);
  const record = JSON.parse(json!);
  const session = parseServiceSession(record.session);
  const digest = record.rendererSourceDigest;
  assert.ok(typeof digest === "string" && /^[a-f0-9]{64}$/u.test(digest));
  assert.equal(session.owner, `wgpu:sourcing:prototype:${digest}`);
  assert.equal(birth(session.pid), started, "WGPU renderer is outside the managed launcher");
  await writeFile(join(out, "ready.json"), JSON.stringify({ session, rendererSourceDigest: digest }) + "\n", { flag: "wx" });
  const child = Bun.spawn([process.execPath, join(import.meta.dir, "wgpu-grid-keyboard-smoke.ts"), "en", "de"], {
    cwd: workspace,
    env: { ...process.env, SOURCING_WGPU_PID: String(session.pid), SOURCING_WGPU_PROFILE: "prototype", SOURCING_WGPU_RENDERER_SOURCE_DIGEST: digest, JOURNEY_ARTIFACTS: join(out, "journeys") },
    stdin: "ignore", stdout: "inherit", stderr: "inherit",
  });
  const status = await child.exited;
  assert.equal(birth(session.pid), started, "WGPU renderer left the managed launcher during acceptance");
  process.exit(status);
}

const [attempt] = args;
assert.ok(attempt && /^[a-z0-9][a-z0-9-]{0,47}$/.test(attempt) && args.length === 1);
const out = join(generated, attempt);
mkdirSync(out, { mode: 0o700 });
const owner = { command: "repo", args: ["./📜️script.ts", "dev", "playground", "sourcing", "wgpu", "prototype"], env: { ...process.env, SEMIO_BUILD_MODE: "prototype" } };
const watcher = (pid: number) => ({ command: "repo", args: [...tools, import.meta.path, "--watch", attempt, String(pid)] });
process.exit(await runLifecycle(owner, watcher, out));
