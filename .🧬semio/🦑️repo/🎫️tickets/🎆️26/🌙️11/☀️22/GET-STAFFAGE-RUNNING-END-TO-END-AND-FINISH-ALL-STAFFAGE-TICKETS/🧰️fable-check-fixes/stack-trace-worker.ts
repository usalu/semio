/** 🧵 Runs `stack-trace.ts` with the same arguments in a worker thread, as the check pool does with its tasks (`--workers` above 1), to see what the smaller stack of a worker changes.
 * Usage: `bun stack-trace-worker.ts <asset document json> pose <pose id>`. */
import { fileURLToPath } from "node:url";
import { Worker } from "node:worker_threads";

const worker = new Worker(fileURLToPath(new URL("./stack-trace.ts", import.meta.url)), { argv: process.argv.slice(2) });
worker.on("error", (error) => console.log(`worker error: ${(error as Error).stack ?? error}`));
worker.on("exit", (code) => process.exit(code));
