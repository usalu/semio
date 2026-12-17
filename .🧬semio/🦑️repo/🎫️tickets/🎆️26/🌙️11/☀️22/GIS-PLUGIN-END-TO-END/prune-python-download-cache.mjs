import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { basename, join } from "node:path";

const [uv, action, scope] = process.argv.slice(2);
if (basename(uv ?? "") !== "uv" || !["help", "prune", "prune-downloads"].includes(action)) {
  throw new Error("Specify the installed repository uv executable and help, prune, or prune-downloads.");
}
const state = process.env.SEMIO_MACHINE_STATE_DIRECTORY;
if (scope && (scope !== "relocated" || !state)) throw new Error("Specify the relocated machine state.");
const cache = scope === "relocated" ? join(state, "b", "d", "m", "python", "uv-cache") : join(homedir(), ".cache", "uv");
const args = action === "help" ? ["cache", "prune", "--help"] : ["cache", "prune", "--cache-dir", cache];
if (action === "prune-downloads") args.push("--ci");
const result = spawnSync(uv, args, { stdio: "inherit", timeout: 60000 });
if (result.error) throw result.error;
process.exitCode = result.status ?? 1;
