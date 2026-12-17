/** 🧪 Verifies that an independent slice request books a persisted cancelled-worker peak. */
import {spawn} from "node:child_process";
import {observeTreeMegabytesV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {mkdtemp, rm} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {expect, test} from "bun:test";
import {createSlicePoolV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {learnedHostSlicePeakV1, recordHostSlicePeakV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/📈️learn/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

const wait = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

const unlearned = 256;
const margin = 11500;
const ceiling = 1024;
const root = fileURLToPath(new URL(".", import.meta.url));
const request = {root, arguments: ["run", "cad-editor:build"]};

test("a later slice books the persisted own-tree peak after the history threshold", async () => {
    const directory = await mkdtemp(fileURLToPath(new URL("./🗑️generated/cp-", import.meta.url)));
    const environment = {SEMIO_HOST_CAPACITY_DIRECTORY: directory};
    const read = (scope?: string, kind?: string, exact?: boolean) =>
        learnedHostSlicePeakV1(environment, ceiling, Date.now, scope, kind, exact);
    const writes: Promise<void>[] = [];
    let scope: string | undefined;
    let kind: string | undefined;

    async function attempt(input: typeof request) {
        let childPid = 0;
        let tree = 0;
        let childMemory = 0;
        const controller = new AbortController();
        const asks: number[] = [];
        let sampled = false;
        const pool = createSlicePoolV1({
            workerUrl: new URL("file:///unused.mjs"), maximum: 1, hostMegabytes: 16384,
            heartbeatMilliseconds: 10, sampleMilliseconds: 10, graceMilliseconds: 50,
            unlearnedMegabytes: 1,
            coalesce: {gatherMilliseconds: 0, maximumTasks: 32},
            elasticity: {unmeasuredMegabytes: unlearned, maximumMegabytes: ceiling, hostCapBasisPoints: 10000, minimumMegabytes: 1, leanBasisPoints: 10000, measuredBookingBasisPoints: margin},
            headroom: () => ({limitBytes: Infinity, currentBytes: 0, availableBytes: 8192 * 1048576}),
            hostPressure: () => "normal", wardenHold: () => undefined, wardenHolds: () => false, awaitCalm: async () => 0, observe: async (pid: number) => { if (!childPid) return null; const all = await observeTreeMegabytesV1(pid, undefined, undefined, undefined, undefined, "resident"); const child = await observeTreeMegabytesV1(childPid, undefined, undefined, undefined, undefined, "resident"); if (all && child) { tree = Math.max(tree, all); childMemory = child; sampled = true; } return all; },
            learned: {read, write: (amount: number, nextScope?: string, nextKind?: string) => {
                scope = nextScope;
                kind = nextKind;
                writes.push(recordHostSlicePeakV1(environment, amount, ceiling, Date.now, nextScope, nextKind));
            }},
            reserve: async ({megabytes}: {megabytes: number}) => {
                asks.push(megabytes);
                return {megabytes, attach: () => undefined, release: () => undefined};
            },
            createWorker: () => {
                const child = spawn("python3", [fileURLToPath(new URL("./worker-memory-physical-fixture-dec13.py", import.meta.url))], {detached: true, stdio: ["ignore", "pipe", "inherit"]});
                child.stdout.on("data", chunk => { childPid = Number(String(chunk).trim()); });
                const gone = new Promise<void>(resolve => child.once("exit", () => resolve()));
                return {pid: child.pid, on: (event: string, handler: (...args: any[]) => void) => child.on(event, handler), send: () => true, terminate: async () => { if (child.exitCode === null && child.signalCode === null) process.kill(-child.pid!, "SIGTERM"); await gone; }};
            },
            reaper: {reap: async () => 0, killNow: () => undefined},
            claims: {claim: () => undefined, release: () => undefined},
        });
        let failure: unknown;
        const run = pool.run(input, {signal: controller.signal}).catch(error => { failure = error; });
        try {
            for (let count = 0; !sampled && count < 1000; count++) await wait(10);
            if (!sampled) throw new Error("worker did not sample; asks="+JSON.stringify(asks), {cause: failure});
            await wait(100);
        } finally {
            controller.abort(new Error("cancelled fixture"));
            await run;
            await pool.close();
        }
        await Promise.all(writes);
        expect(asks).toHaveLength(1);
        expect(tree).toBeGreaterThan(childMemory);
        expect(tree).toBeLessThan(128);
        console.log(JSON.stringify({tree, childMemory, booking: asks[0]}));
        return {booking: asks[0], tree};
    }

    try {
        const threshold = BUILD_HOST_CAPACITY_POLICY_V1.estimates.minimumSamples;
        const samples = [];
        for (let index = 0; index < threshold; index++) { const result = await attempt(request); expect(result.booking).toBe(unlearned); samples.push(result.tree); }
        expect(writes).toHaveLength(threshold);
        expect(scope).toContain(root);
        expect(kind).toBe("tasks");
        const learned = read(scope, kind, true);
        expect(learned).toBeGreaterThan(0);
        expect(read("/tmp/unrelated", "owners")).toBe(0);
        const independent = await attempt(request);
        expect(independent.booking).toBe(Math.ceil(learned * margin / 10000));
        console.log(JSON.stringify({samples, learned, independentBooking: independent.booking}));
    } finally {
        await rm(directory, {force: true, recursive: true});
    }
});
