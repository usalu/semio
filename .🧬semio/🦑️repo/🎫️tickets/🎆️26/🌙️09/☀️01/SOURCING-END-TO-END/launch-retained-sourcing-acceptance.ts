import { strict as assert } from "node:assert";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { runLifecycle } from "./retained-lifecycle.ts";

const [attempt, cut, ...extra] = process.argv.slice(2);
assert.ok(attempt && /^[a-z0-9][a-z0-9-]{0,47}$/.test(attempt) && extra.length === 0);
assert.ok(cut === undefined || /^[0-9a-f]{64}$/.test(cut));
const out = join(import.meta.dir, "🗑️generated", attempt);
mkdirSync(out, { mode: 0o700 });
const repo = process.env.SEMIO_REPO_BINARY || "repo";
const owner = { command: repo, args: ["./📜️script.ts", "dev", "playground", "sourcing", "react", "prototype", cut === undefined ? "--source-cut" : `--source-cut=${cut}`], env: { ...process.env, SEMIO_BUILD_MODE: "prototype" } };
const watcher = (pid: number) => ({ command: repo, args: ["tools", "exec", "--light", "bun", "--", join(import.meta.dir, "await-managed-sourcing.ts"), String(pid), cut ?? "--retained"] });
process.exit(await runLifecycle(owner, watcher, out));
