/** 🧪 Verifies that an independent slice request books a persisted cancelled-worker peak. */
import {mkdtemp, rm} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {expect, test} from "bun:test";
import {createSlicePoolV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {learnedHostSlicePeakV1, recordHostSlicePeakV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/📈️learn/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

const wait = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));
const peak = 3072;
const unlearned = 4096;
const margin = 11500;
const ceiling = 8192;
const root = "/tmp/cancelled-slice-persisted";
const request = {root, arguments: ["run", "cad-editor:build"]};

test("a later slice books the persisted own-tree peak after the history threshold", async () => {
    const directory = await mkdtemp(fileURLToPath(new URL("./🗑️generated/cp-", import.meta.url)));
    const environment = {SEMIO_HOST_CAPACITY_DIRECTORY: directory};
    const read = (scope?: string, kind?: string, exact?: boolean) =>
        learnedHostSlicePeakV1(environment, ceiling, Date.now, scope, kind, exact);
    const writes: Promise<void>[] = [];
    let scope: string | undefined;
    let kind: string | undefined;

    async function attempt(input: typeof request, observed: number) {
        const controller = new AbortController();
        const asks: number[] = [];
        let sampled = false;
        const pool = createSlicePoolV1({
            workerUrl: new URL("file:///unused.mjs"), maximum: 1, hostMegabytes: 16384,
            heartbeatMilliseconds: 10, sampleMilliseconds: 10, graceMilliseconds: 50,
            unlearnedMegabytes: 2048,
            coalesce: {gatherMilliseconds: 0, maximumTasks: 32},
            elasticity: {unmeasuredMegabytes: unlearned, maximumMegabytes: ceiling, hostCapBasisPoints: 10000, minimumMegabytes: 512, leanBasisPoints: 10000, measuredBookingBasisPoints: margin},
            headroom: () => ({limitBytes: Infinity, currentBytes: 0, availableBytes: 8192 * 1048576}),
            hostPressure: () => "normal", wardenHold: () => undefined, wardenHolds: () => false, awaitCalm: async () => 0, observe: async () => {sampled = true; return observed;},
            learned: {read, write: (amount: number, nextScope?: string, nextKind?: string) => {
                scope = nextScope;
                kind = nextKind;
                writes.push(recordHostSlicePeakV1(environment, amount, ceiling, Date.now, nextScope, nextKind));
            }},
            reserve: async ({megabytes}: {megabytes: number}) => {
                asks.push(megabytes);
                return {megabytes, attach: () => undefined, release: () => undefined};
            },
            createWorker: () => ({pid: 4242, on: () => undefined, send: () => true, terminate: async () => 0}),
            reaper: {reap: async () => 0, killNow: () => undefined},
            claims: {claim: () => undefined, release: () => undefined},
        });
        let failure: unknown;
        const run = pool.run(input, {signal: controller.signal}).catch(error => { failure = error; });
        try {
            for (let count = 0; !sampled && count < 100; count++) await wait(10);
            if (!sampled) throw new Error("worker did not sample; asks="+JSON.stringify(asks), {cause: failure});
            await wait(20);
        } finally {
            controller.abort(new Error("cancelled fixture"));
            await run;
            await pool.close();
        }
        await Promise.all(writes);
        expect(asks).toHaveLength(1);
        return asks[0];
    }

    try {
        const threshold = BUILD_HOST_CAPACITY_POLICY_V1.estimates.minimumSamples;
        for (let index = 0; index < threshold; index++) expect(await attempt(request, peak)).toBe(unlearned);
        expect(writes).toHaveLength(threshold);
        expect(scope).toContain(root);
        expect(kind).toBe("tasks");
        expect(read(scope, kind, true)).toBe(peak);
        expect(read("/tmp/unrelated", "owners")).toBe(0);
        expect(await attempt(request, 0)).toBe(Math.ceil(peak * margin / 10000));
        expect(writes).toHaveLength(threshold);
    } finally {
        await rm(directory, {force: true, recursive: true});
    }
});
