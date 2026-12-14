import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const stage = join(import.meta.dir, "🗑️generated", "host-sampling-consumer-recovery");
const manifest = readFileSync(join(stage, "updates.json"));
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
assert.equal(hash(manifest), "a3041e2268eb2c94abd2a680d5933150c22850a3a2f20e0da62d1bcab51e082b");
const rows: [string, string, string, string][] = JSON.parse(manifest.toString());
const roles = ["🔌️host", "🛰️shard"];
const temp = mkdtempSync(join(import.meta.dir, "🗑️generated", "capacity-sampler-fixture-"));
const stub = join(temp, "sampler.ts");
writeFileSync(stub, 'export const hostAvailableBytesV1 = () => globalThis[Symbol.for("semio.sampler.fixture.available")];');
const setting = Symbol.for("semio.sampler.fixture.available");
const values: Record<symbol, number | undefined> = globalThis as never;
const samplerSuffix = "/🌡️host-capacity/📡️sampling/🟦️.ts";

try {
    for (const role of roles) {
        const [path, live, , staged] = rows.find(([path]) => path.endsWith("/" + role + "/🟦️.ts")) ?? [];
        assert.ok(path && live && staged);
        assert.equal(hash(readFileSync(path)), live);
        const exact = readFileSync(join(stage, "tree", path));
        assert.equal(hash(exact), staged);
        const moduleDirectory = dirname(resolve(path));
        let samplerReads = 0;
        const rewritten = exact.toString().replace(/(['"])(\.\.?\/[^'"\n]+)\1/g, (_, quote, dependency) => {
            const absolute = resolve(moduleDirectory, dependency);
            if (absolute.endsWith(samplerSuffix)) {
                samplerReads++;
                return quote + stub + quote;
            }
            return quote + absolute + quote;
        });
        assert.equal(samplerReads, 1, role + " sampler import");
        const fixtureScript = join(temp, role + ".ts");
        writeFileSync(fixtureScript, rewritten);
        const module = await import(pathToFileURL(fixtureScript).href);

        if (role === "🔌️host") {
            const sources = module.hostMetricsSourcesV1({volumes: () => [], directory: temp});
            for (const available of [undefined, 0, 4 * 1024 ** 3]) {
                values[setting] = available;
                const sample = sources.memory();
                assert.ok(sample.totalBytes > 0);
                assert.equal(Object.hasOwn(sample, "freeBytes"), available !== undefined);
                assert.equal(sample.freeBytes, available);
            }
            continue;
        }

        for (const available of [undefined, 0, 4 * 1024 ** 3]) {
            values[setting] = available;
            const self = module.brokenSelfV1("self");
            assert.equal(Object.hasOwn(self, "freeMegabytes"), available !== undefined);
            assert.equal(self.freeMegabytes, available === undefined ? undefined : available / 1024 ** 2);
        }
        assert.equal(module.brokenJobsV1(undefined), 0);
        const policyPath = resolve(moduleDirectory, "../🔣️.json");
        const policy = JSON.parse(readFileSync(policyPath, "utf8"));
        const limits = policy.definitions?.Policy?.const ?? policy;
        const now = 123_000;
        for (const [origin, availableMegabytes] of [["known", 1_000_000], ["unknown", undefined]] as const) {
            const originDirectory = join(temp, ...limits.store.directory, origin);
            mkdirSync(originDirectory, {recursive: true});
            writeFileSync(join(originDirectory, limits.shard.readyFile), JSON.stringify({state: "ready", ready: true, updatedMs: now}));
            writeFileSync(join(originDirectory, limits.shard.memoryFile), JSON.stringify({atMs: now, level: "calm", host: {pressure: "normal", availableMegabytes}}));
        }
        values[setting] = undefined;
        const peers = module.brokenPeersV1(temp, now, module.brokenSelfV1("self"), limits);
        const unknown = peers.find((item: {origin: string}) => item.origin === "unknown");
        const known = peers.find((item: {origin: string}) => item.origin === "known");
        const self = peers.find((item: {origin: string}) => item.origin === "self");
        assert.ok(known.idle);
        assert.equal(unknown.idle, false);
        assert.equal(unknown.why, "low-memory");
        assert.equal(Object.hasOwn(unknown, "availableMegabytes"), false);
        assert.equal(self.idle, false);
        assert.equal(Object.hasOwn(self, "availableMegabytes"), false);
    }
    console.log("Pinned sampler consumer contract: unknown, zero and measured availability; missing capacity never admits a shard");
} finally {
    delete values[setting];
    rmSync(temp, {recursive: true, force: true});
}
