/** 🏷️ The only argument of a process that serves as a slice worker from the snapshot its parent runs from, instead of running a command.
 * @see ../🧵️process/🟨️.mjs `createProcessWorkerV1` */
export const SLICE_WORKER_ROLE_V1 = "--semio-role=slice-worker";

/** 👷️ Serves as a slice worker inside a process started from a captured snapshot: the worker is a literal import, so every snapshot that can start this role carries it and its whole import closure, and every module and data file it reads comes from the generation of its parent, whatever a peer edits meanwhile. */
export async function runCapturedSliceWorkerV1() { await import("../👷️worker.ts"); }
