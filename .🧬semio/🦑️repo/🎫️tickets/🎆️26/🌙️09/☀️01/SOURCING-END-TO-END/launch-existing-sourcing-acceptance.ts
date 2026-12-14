import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { runLifecycle } from "./retained-lifecycle.ts";

const out = join(import.meta.dir, "🗑️generated", "react-existing-dec12");
mkdirSync(out, { mode: 0o700 });
const owner = { command: "repo", args: ["./📜️script.ts", "dev", "playground", "sourcing", "react", "prototype", "--serve-existing"], env: { ...process.env, SEMIO_BUILD_MODE: "prototype" } };
const watcher = (pid: number) => ({ command: "repo", args: ["tools", "exec", "--light", "bun", "--", join(import.meta.dir, "await-managed-sourcing.ts"), String(pid)] });
process.exit(await runLifecycle(owner, watcher, out));
