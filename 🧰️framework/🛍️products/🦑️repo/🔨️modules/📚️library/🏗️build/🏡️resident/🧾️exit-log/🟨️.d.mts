/** 🧾️ The bounded exit log of the host service under its runtime directory: one JSON row per start and per exit (reason, code, signal, memory, cgroup events), the newest `MAXIMUM_ROWS` rows within `MAXIMUM_BYTES`. A service that is killed cannot write its own end, so the row of its start (pid, cgroup) is what lets a client explain the loss.
 * @see ../🏗️composition/🌐️host/🟨️.mjs the service that writes it, ../🚪️client/🛰️plan/🟨️.mjs the client that prints it */
export function appendServiceExitRowV1(directory: any, row: any, { maximumBytes, maximumRows }?: {
    maximumBytes?: number;
    maximumRows?: number;
}): boolean;
/** 🚦️ Completes the one start row of a start that the launcher wrote without a pid (a launchd job starts before its process exists) with the pid of the running service; a start whose row already names a pid is left as it is, so every start keeps exactly one start row. */
export function completeServiceStartRowV1(directory: any, { pid, ...facts }: {
    [x: string]: any;
    pid: any;
}, { maximumBytes, maximumRows }?: {
    maximumBytes?: number;
    maximumRows?: number;
}): boolean;
/** 🛑️ Records why the service of `tag` refused to start (the exit row `startup-refused` with the typed `refusal` `{code,retry,message:{en,de}}`), unless this process already wrote an exit row; the waiting client reads it at once instead of waiting for its start ceiling.
 * @see ../🚪️client/🛰️plan/🟨️.mjs `connectHostV1`, ../🧪️tests/🧾️exit-log/🟦️.ts */
export function appendStartupRefusalRowV1(directory: any, { tag, pid, refusal, now }: {
    tag: any;
    pid?: number;
    refusal: any;
    now?: number;
}): boolean;
/** 📖️ The rows of the exit log, oldest first; a missing or damaged file is no rows. */
export function readServiceExitRowsV1(directory: any): any[];
/** 📐️ The kernel's verdict on a cgroup: the counters of its `memory.events` (`oom_kill`, `high`, ...). */
export function readCgroupEventsV1(path: any, read?: (file: any) => string): {
    [k: string]: number;
} | undefined;
/** 🔎️ Names why the service behind `directory` is gone: the reason its last exit row gives; a launchd start that names no process yet is still starting within `starting` milliseconds, else (its last row is a start whose process is gone) a kill without a trace with the cgroup's `oom_kill` count; otherwise nothing is known. */
export function explainServiceLossV1(directory: any, { alive, events, now, starting }?: {
    alive?: (pid: any) => boolean;
    events?: typeof readCgroupEventsV1;
    now?: number;
    starting?: number;
}): string;
/** 🤝️ The service of `tag` that an earlier client started and that is still starting: the last start row of this tag whose process lives, is younger than `maximumAge` and has no exit row after it. A client that gave up waiting (its ceiling) leaves that service running, so the next client waits for it instead of starting a second service that competes for the same locks and restarts the cold start.
 * @see ../🚪️client/🛰️plan/🟨️.mjs `connectHostV1`, ../🧪️tests/🧾️exit-log/🟦️.ts */
export function startingServiceV1(directory: any, tag: any, { alive, now, maximumAge }: {
    alive?: (pid: any) => boolean;
    now?: number;
    maximumAge: any;
}): {
    pid: any;
    alive: () => boolean;
};
