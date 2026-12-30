import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { admittedPreflightGateV1 } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🚦️preflight/admission.ts")).href);
const root = import.meta.dir + "/🗑️generated/preflight-cancel-fixture";
await mkdir(root,{recursive:true});
for (const stage of ["before-admission","catalogue"]) {
    const controller = new AbortController();
    const reason = new Error("release preflight stopped");
    const calls: string[] = [];
    if (stage === "before-admission") controller.abort(reason);
    const ports = {
        withheld: async () => { calls.push("catalogue"); controller.abort(reason); return []; },
        storage: async () => { calls.push("storage"); return undefined; },
        entries: async () => [],
        pages: async () => [],
        link: async () => [],
        lockStale: async () => false,
    };
    await assert.rejects(admittedPreflightGateV1(root, ["dev","playground","lowpoly","react","release","--check"], {SEMIO_LANGUAGE:"en"}, () => {}, ports, controller.signal,
        async (body: () => Promise<number | undefined>, signal: AbortSignal) => {
            assert.equal(signal, controller.signal);
            return body();
        }), (error) => error === reason);
    assert.deepEqual(calls, stage === "catalogue" ? ["catalogue"] : []);
}
console.log("Preflight cancels before admission and during the catalogue check");
