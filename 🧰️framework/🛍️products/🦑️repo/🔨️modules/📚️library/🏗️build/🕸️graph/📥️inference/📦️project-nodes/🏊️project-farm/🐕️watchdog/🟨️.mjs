/** 🐕️ The watchdog thread of a farm worker: a closed channel to the read is only noticed by an event loop that runs, and the inference of a project holds the loop of the worker for minutes, so this thread (a loop of its own) looks every `watchMilliseconds` whether the read that started the worker is alive and, on POSIX, still its parent (a dead parent hands its children to pid 1), and ends the whole process when it is not, whatever it computes.
 * It is a source text without imports that the worker starts as a blob thread, because a thread never inherits the loader of the process that starts it, so a module file would load from the live tree even in a process that runs from a sealed snapshot.
 * @see ../../../🧭️script-inputs/🪆️heavy-questions/🧪️tests/🪦️orphan/🟦️.ts
 * @see ../🧪️tests/🪦️busy-orphan/🟦️.ts
 * @see ../🪆️captured/🟨️.mjs */
export const WATCHDOG_SOURCE_V1 = "import { workerData } from \"node:worker_threads\";\nconst { parentPid, watchMilliseconds = 1000, windows = process.platform === \"win32\" } = workerData;\nconst alive = pid => { try { process.kill(pid, 0); return true; } catch (error) { return error?.code === \"EPERM\"; } };\nsetInterval(() => { if (!alive(parentPid) || !windows && process.ppid !== parentPid) { try { process.kill(process.pid, \"SIGKILL\"); } catch {} process.exit(1); } }, watchMilliseconds);\n";

/** 🚀️ Starts the watchdog thread of this process over the parent it has now. The thread is the global (web) `Worker`: the `Worker` of `node:worker_threads` refuses a blob URL, and a module file of this source would run nothing. A refusal throws, so no child works unwatched. */
export function startParentWatchdogV1() {
  new globalThis.Worker(URL.createObjectURL(new Blob([WATCHDOG_SOURCE_V1], { type: "text/javascript" })), { workerData: { parentPid: process.ppid } }).unref();
}
