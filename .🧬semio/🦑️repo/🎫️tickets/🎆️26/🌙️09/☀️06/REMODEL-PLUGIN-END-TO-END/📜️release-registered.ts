/** 📦️ Runs the Pages release staging workflow with the repo registry owning each build tool. */
import { join } from "node:path";

const mode = process.argv[2];
if (process.argv.length !== 3 || (mode !== "--bundle-only" && mode !== "--verify")) {
  throw new Error("Specify --bundle-only or --verify.");
}
const script = join(import.meta.dir, mode === "--bundle-only" ? "🐍️release-build-1226.sh" : "🐍️release-verify-1226.sh");
const args = mode === "--bundle-only" ? [mode] : [];
const child = Bun.spawn(["sh", script, ...args], { stdin: "inherit", stdout: "inherit", stderr: "inherit" });
const terminate = (signal: "SIGINT" | "SIGTERM") => child.kill(signal);
const interrupt = () => terminate("SIGINT");
const stop = () => terminate("SIGTERM");
process.once("SIGINT", interrupt);
process.once("SIGTERM", stop);
try {
  process.exitCode = await child.exited;
} finally {
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", stop);
}
