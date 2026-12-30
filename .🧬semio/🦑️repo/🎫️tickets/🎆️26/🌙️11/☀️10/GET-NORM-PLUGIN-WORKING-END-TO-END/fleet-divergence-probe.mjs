import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [replicationRoot, store] = process.argv.slice(2);
const source = name => pathToFileURL(resolve(replicationRoot, name, "🟦️.ts")).href;
const watchdog = setTimeout(() => process.exit(124), 15000);
const journal = await import(source("📒️journal"));
const attest = await import(source("🩺️attest"));

async function observe(label, read) {
    const started = performance.now();
    try {
        const signal = AbortSignal.timeout(5000);
        const count = await read(signal);
        signal.throwIfAborted();
        console.log(JSON.stringify({ label, result: "complete", count, milliseconds: Math.round(performance.now() - started) }));
    } catch (error) {
        console.log(JSON.stringify({ label, result: error.name, milliseconds: Math.round(performance.now() - started) }));
    }
}

await observe("production divergence report", async signal => (await attest.fleetManifestDivergedOriginsV1(store, Date.now(), signal)).size);
await observe("published origin attestations", async signal => {
    const origins = await journal.listOriginsV1(store);
    let count = 0;
    for (let index = 0; index < origins.length; index += 4) {
        signal.throwIfAborted();
        const rows = await Promise.all(origins.slice(index, index + 4).map(origin => attest.readAttestationV1(store, origin, signal)));
        count += rows.filter(Boolean).length;
    }
    return count;
});
clearTimeout(watchdog);
