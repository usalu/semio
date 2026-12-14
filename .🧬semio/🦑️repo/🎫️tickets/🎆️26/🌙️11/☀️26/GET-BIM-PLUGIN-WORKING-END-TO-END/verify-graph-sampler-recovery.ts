import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {availableParallelism, totalmem} from "node:os";

const stage = join(import.meta.dir, "🗑️generated", "host-sampling-build-recovery");
const manifest = readFileSync(join(stage, "updates.json"));
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
assert.equal(hash(manifest), "6a0d70b7a7af5c1bed1d727ffb6f608629f2b7849228e6de49f3086b7b3d53ba");
const rows: [string, string, string, string][] = JSON.parse(manifest.toString());
const suffixes = ["/🌐️owner-pool/🏃️runner/🟨️.mjs", "/🏭️walk-farm/🟨️.mjs"];
const temp = mkdtempSync(join(import.meta.dir, "🗑️generated", "graph-sampler-fixture-"));
const stub = join(temp, "sampler.mjs");
const setting = Symbol.for("semio.sampler.fixture.available");
const values: Record<symbol, number | undefined> = globalThis as never;
writeFileSync(stub, 'export const hostAvailableBytesV1 = () => globalThis[Symbol.for("semio.sampler.fixture.available")];');
const samplerSuffix = "/🌡️host-capacity/📡️sampling/🟦️.ts";
const overlays = new Map<string, {loader: "js" | "ts"; source: string}>();
const sourceEntries: string[] = [];

try {
    for (const [path, live, , staged] of rows) {
        assert.equal(hash(readFileSync(path)), live);
        const exact = readFileSync(join(stage, "tree", path));
        assert.equal(hash(exact), staged);
        assert.equal(exact.includes("hostAvailableOrFreeBytesV1"), false);
        if (!path.endsWith(".mjs") && !path.endsWith(".ts")) continue;
        const absolute = resolve(path);
        const role = suffixes.findIndex(suffix => path.endsWith(suffix));
        let body = exact.toString();
        if (role >= 0) {
            sourceEntries[role] = absolute;
            let rewrites = 0;
            body = body.replace(/(['"])(\.\.?\/[^'"\n]+)\1/g, (original, quote, dependency) => {
                if (!resolve(dirname(absolute), dependency).endsWith(samplerSuffix)) return original;
                rewrites++;
                return quote + stub + quote;
            });
            assert.equal(rewrites, 1, path);
        }
        overlays.set(absolute, {loader: path.endsWith(".ts") ? "ts" : "js", source: body});
    }
    const stateStage = join(import.meta.dir, "🗑️generated", "state-opening-repair");
    const stateManifest = readFileSync(join(stateStage, "manifest.json"));
    assert.equal(hash(stateManifest), "32a5e5d12325f3832137e59a7f9ed2982aa2914a1f22a043c5793550d6f815b9");
    const state = JSON.parse(stateManifest.toString());
    const stateBody = readFileSync(join(stateStage, "opening.ts"));
    assert.equal(hash(readFileSync(state.path)), state.preimage);
    assert.equal(hash(stateBody), state.postimage);
    overlays.set(resolve(state.path), {loader: "ts", source: stateBody.toString()});
    assert.equal(sourceEntries.filter(Boolean).length, suffixes.length);
    const loaded = new Set<string>();
    const escape = (path: string) => path.replace(/[.*+?^\${}()|[\]\\]/g, "\\$&");
    const filter = new RegExp("^(?:" + [...overlays.keys()].map(escape).join("|") + ")$");
    Bun.plugin({name: "pinned-graph-sampler-fixture", setup(builder) {
        builder.onLoad({filter}, ({path}) => {
            const overlay = overlays.get(path);
            if (!overlay) throw Error("Unexpected overlay input " + path);
            loaded.add(path);
            return {contents: overlay.source, loader: overlay.loader};
        });
    }});
    const owner = await import(pathToFileURL(sourceEntries[0]).href);
    const farm = await import(pathToFileURL(sourceEntries[1]).href);
    assert.ok(sourceEntries.every(path => loaded.has(path)));
    const sizing = await import(pathToFileURL(resolve(dirname(sourceEntries[0]), "../🟦️.ts")).href);

    const counts = {children: 32, childMegabytes: 1536};
    values[setting] = undefined;
    const unknown = await owner.defaultOwnerPoolCapacityV1(counts);
    assert.equal(unknown.children, 0);
    assert.equal(unknown.reason, "nothing-fits");
    assert.equal(unknown.limit.freeMegabytes, 0);
    assert.equal(unknown.limit.children, counts.children);
    assert.equal(farm.walkFarmSizeV1(farm.walkFarmCapacityV1()), 0);
    assert.equal(farm.walkFarmSizeV1({cpus: 16, availableBytes: NaN}), 0);
    assert.equal(farm.walkFarmSizeV1({cpus: 16, availableBytes: undefined}), 0);
    for (const availableBytes of [0, 512 * 1024 ** 2, 8 * 1024 ** 3]) {
        values[setting] = availableBytes;
        assert.deepEqual(await owner.defaultOwnerPoolCapacityV1(counts), sizing.ownerPoolSizingV1({
            host: {
                cores: availableParallelism(), totalMegabytes: Math.round(totalmem() / 1024 ** 2),
                availableMegabytes: Math.round(availableBytes / 1024 ** 2), pressure: "normal", load: null,
                swapOutMegabytesPerSecond: null, foreground: {cpu: 1, unrealizedMegabytes: 0, waiters: 0},
            },
            ...counts,
        }));
        assert.equal(farm.walkFarmCapacityV1().availableBytes, availableBytes);
    }
    const controlledGrant = {cpus: 16, availableBytes: 2 * 1024 ** 3, reserveBytes: 1024 ** 3};
    farm.bindWalkFarmCapacityV1(() => controlledGrant);
    assert.deepEqual(farm.walkFarmCapacityV1(), controlledGrant);
    assert.equal(farm.walkFarmSizeV1(controlledGrant), 0);
    console.log("Pinned graph modules passed missing-sample, finite-sample and explicit-grant controls without launching a worker");
} finally {
    delete values[setting];
    rmSync(temp, {recursive: true, force: true});
}
