import assert from "node:assert/strict";
import {resolve} from "node:path";
const {withExistingCheckoutSnapshotV1} = await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));

const source = process.argv[2];
const endpoint = process.argv[3];
assert(source && endpoint);
const abort = AbortSignal.timeout(50 * 60_000);
await withExistingCheckoutSnapshotV1(resolve("."), source, abort, async snapshot => {
    console.log("Held exact checkout generation " + snapshot.id + " while fresh Process3D starts.");
    while (!abort.aborted) {
        const response = await fetch(endpoint,{signal:AbortSignal.timeout(1500)}).catch(()=>undefined);
        if (response?.ok) {
            console.log("Process3D HTTP endpoint is ready.");
            return;
        }
        if (!await Bun.file(snapshot.root + "/Cargo.toml").exists() && !await Bun.file(snapshot.root + "/📜️script.ts").exists()) {
            throw Error("The source snapshot disappeared while a lease and live holder were active.");
        }
        await Bun.sleep(2000);
    }
    abort.throwIfAborted();
});
