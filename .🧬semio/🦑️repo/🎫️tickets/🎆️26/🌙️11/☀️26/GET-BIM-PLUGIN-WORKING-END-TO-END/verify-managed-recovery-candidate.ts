import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {availableParallelism, totalmem} from "node:os";

const stage = join(import.meta.dir, "🗑️generated", "managed-recovery-candidate");
const manifest = readFileSync(join(stage, "updates.json"));
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
assert.equal(hash(manifest), "b7cd745773be29b20b6f895d3dcb8a9b0cd0181b327d9b5e8795e6e624cd297c");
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
    const cacheLibrary = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
    const cache = await import(pathToFileURL(join(cacheLibrary, "🏗️build/🧹️cache-gc/⌨️command/🟦️.ts")).href);
    assert.equal(typeof cache.runCacheLedgerCommandV1, "function");
    const ledgerHome = join(cacheLibrary, "⚡️caching/💾️storage/🧾️ledger");
    const ledger = await import(pathToFileURL(join(ledgerHome, "🟦️.ts")).href);
    const [policyPath] = rows.find(([path]) => resolve(path) === join(ledgerHome, "🔣️policy.json"))!;
    const policy = ledger.readCacheLedgerV1(JSON.parse(readFileSync(join(stage, "tree", policyPath), "utf8")));
    assert.equal(ledger.classifyCachePathV1(policy, "host", ".snapshot-leases/held.sqlite").id, "source-snapshot-leases");
    console.log("Exact recovery candidate loaded graph and cache command modules and passed capacity and snapshot custody controls");
} finally {
    delete values[setting];
    rmSync(temp, {recursive: true, force: true});
}
