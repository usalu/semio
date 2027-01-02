import { expect, test } from "bun:test";
import { watchBimIfcSuccessorV1 } from "./bim-ifc-successor-watch.ts";

const id = "20270101T045909792Z-88579-e77rvy";
const command = "repo tools exec --light bun -- ./ticket/bim-r09-approved-handoff.ts 63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a";
const running = { version: 1, id, pid: 88579, state: "running", command: command.slice(0, -24) };
const completed = { ...running, state: "finished", exitCode: 0 };
const preview = "1".repeat(64);

test("waits behind the live r09 owner then starts the corrected IFC candidate once", async () => {
    const seen: string[] = [];
    let waits = 0;
    const result = await watchBimIfcSuccessorV1({ id, command, signal: new AbortController().signal }, {
        readRun: async () => waits === 0 ? running : completed,
        alive: async pid => { expect(pid).toBe(running.pid); return true; },
        wait: async () => { waits++; },
        preflight: async () => { seen.push("review"); return preview; },
        launch: async pin => { seen.push(pin); },
    });
    expect(waits).toBe(1);
    expect(result).toBe(preview);
    expect(seen).toEqual(["review", preview]);
});

test("accepts a process exit racing the live check only with the terminal managed record", async () => {
    const rows = [running, completed];
    let launched = 0;
    await watchBimIfcSuccessorV1({ id, command, signal: new AbortController().signal }, {
        readRun: async () => rows.shift()!,
        alive: async () => false,
        wait: async () => { throw Error("terminal owner must not wait"); },
        preflight: async () => preview,
        launch: async () => { launched++; },
    });
    expect(launched).toBe(1);
});

test("a stale run, foreign launcher or failed r09 never starts a duplicate build", async () => {
    for (const [run, error] of [
        [running, "no live process"],
        [{ ...completed, command: "repo tools exec --light bun -- ./foreign.ts" }, "Unexpected r09 run command"],
        [{ ...completed, exitCode: 1 }, "Approved r09 handoff failed"],
    ] as const) {
        await expect(watchBimIfcSuccessorV1({ id, command, signal: new AbortController().signal }, {
            readRun: async () => run,
            alive: async () => false,
            wait: async () => { throw Error("unexpected wait"); },
            preflight: async () => { throw Error("unexpected preflight"); },
            launch: async () => { throw Error("unexpected launch"); },
        })).rejects.toThrow(error);
    }
});

test("aborting while the approved job is live prevents successor preflight", async () => {
    const ctrl = new AbortController();
    await expect(watchBimIfcSuccessorV1({ id, command, signal: ctrl.signal }, {
        readRun: async () => running,
        alive: async () => true,
        wait: async () => ctrl.abort(Error("watch stopped")),
        preflight: async () => { throw Error("unexpected preflight"); },
        launch: async () => { throw Error("unexpected launch"); },
    })).rejects.toThrow("watch stopped");
});
