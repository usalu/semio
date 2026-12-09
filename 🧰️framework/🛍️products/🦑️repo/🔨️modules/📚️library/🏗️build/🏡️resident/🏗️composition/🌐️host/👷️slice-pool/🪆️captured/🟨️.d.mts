/** 🏷️ The only argument of a process that serves as a slice worker from the snapshot its parent runs from. */
export const SLICE_WORKER_ROLE_V1:"--semio-role=slice-worker";
/** 👷️ Serves as a slice worker inside a process started from a captured snapshot. */
export function runCapturedSliceWorkerV1():Promise<void>;
