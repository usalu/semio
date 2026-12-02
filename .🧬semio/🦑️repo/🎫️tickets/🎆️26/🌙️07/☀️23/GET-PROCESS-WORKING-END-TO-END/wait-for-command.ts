/** 🚦️ Keeps a guarded command attached until it exits, including across suspension and resume. */
import { spawn } from "node:child_process";
import { constants } from "node:os";
import { writeFileSync } from "node:fs";

const [command, ...args] = process.argv.slice(2);
if (!command) throw new Error("Missing guarded command");

const { SEMIO_GUARDED_COMMAND_STATUS_FILE: resultFile, ...env } = process.env;
const child = spawn(command, args, { stdio: "inherit", env });
const interrupt = () => child.kill("SIGINT");
const terminate = () => child.kill("SIGTERM");
process.on("SIGINT", interrupt);
process.on("SIGTERM", terminate);

let exitCode = 1;
try {
  exitCode = await new Promise<number>((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", (code, signal) => resolve(code ?? (signal ? 128 + constants.signals[signal] : 1)));
  });
  process.exitCode = exitCode;
} finally {
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", terminate);
  if (resultFile) writeFileSync(resultFile, `${exitCode}\n`);
}
