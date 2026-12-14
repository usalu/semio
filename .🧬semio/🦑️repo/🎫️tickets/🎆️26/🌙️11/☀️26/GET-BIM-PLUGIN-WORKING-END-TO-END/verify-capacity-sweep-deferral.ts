import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const stage = join(import.meta.dir, "🗑️generated", "host-sampling-and-sweep-deferral");
const manifest = readFileSync(join(stage, "updates.json"));
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
assert.equal(hash(manifest), "1c57e83ed0bdaa75afffd5c96b4462f993d6f0b0ec24365252360319dffa18e1");
const rows: [string, string, string, string][] = JSON.parse(manifest.toString());
const temp = mkdtempSync(join(import.meta.dir, "🗑️generated", "capacity-sweep-fixture-"));
const stub = join(temp, "sampler.ts");
writeFileSync(stub, 'export const hostAvailableBytesV1 = () => globalThis[Symbol.for("semio.sampler.fixture.available")];');
const setting = Symbol.for("semio.sampler.fixture.available");
const values: Record<symbol, number | undefined> = globalThis as never;
const samplerSuffix = "/🌡️host-capacity/📡️sampling/🟦️.ts";
const roles = new Map([
    ["/🔌️host/🟦️.ts", join(temp, "metrics.ts")],
    ["/🛰️shard/🟦️.ts", join(temp, "shard.ts")],
    ["/🏃️sweep/🟦️.ts", join(temp, "sweep.ts")],
]);
const resolved = new Map<string, string>();

try {
    for (const [path, live, , staged] of rows) {
        assert.equal(hash(readFileSync(path)), live);
        assert.equal(hash(readFileSync(join(stage, "tree", path))), staged);
        const role = [...roles.keys()].find(ends => path.endsWith(ends));
        if (role) resolved.set(resolve(path), roles.get(role)!);
    }
    assert.equal(resolved.size, 3);
    for (const [path, , , staged] of rows) {
        const fixtureScript = resolved.get(resolve(path));
        if (!fixtureScript) continue;
        const exact = readFileSync(join(stage, "tree", path));
        assert.equal(hash(exact), staged);
        const moduleDirectory = dirname(resolve(path));
        const rewritten = exact.toString().replace(/(['"])(\.\.?\/[^'"\n]+)\1/g, (_, quote, dependency) => {
            const absolute = resolve(moduleDirectory, dependency);
            const testPath = absolute.endsWith(samplerSuffix) ? stub : resolved.get(absolute) ?? absolute;
            return quote + testPath + quote;
        });
        writeFileSync(fixtureScript, rewritten);
    }

    const metricsModule = await import(pathToFileURL(roles.get("/🔌️host/🟦️.ts")!).href);
    const shard = await import(pathToFileURL(roles.get("/🛰️shard/🟦️.ts")!).href);
    const sweep = await import(pathToFileURL(roles.get("/🏃️sweep/🟦️.ts")!).href);
    const sources = metricsModule.hostMetricsSourcesV1({volumes: () => [], directory: temp});
    for (const available of [undefined, 0, 4 * 1024 ** 3]) {
        values[setting] = available;
        const sample = sources.memory();
        const self = shard.brokenSelfV1("self");
        assert.ok(sample.totalBytes > 0);
        assert.equal(Object.hasOwn(sample, "freeBytes"), available !== undefined);
        assert.equal(sample.freeBytes, available);
        assert.equal(Object.hasOwn(self, "freeMegabytes"), available !== undefined);
        assert.equal(self.freeMegabytes, available === undefined ? undefined : available / 1024 ** 2);
    }

    const [shardPath] = rows.find(([path]) => path.endsWith("/🛰️shard/🟦️.ts"))!;
    const policy = JSON.parse(readFileSync(resolve(dirname(shardPath), "../🔣️.json"), "utf8"));
    const now = 123_000;
    const {capMegabytes: cap, reserveMegabytes: reserve, ceilingMegabytes: ceiling, jobsMaximum: maximum} = policy.check.memory;
    const minimum = reserve + ceiling;
    const oracleCases = [null, 0, minimum - 1, minimum, minimum + ceiling, 60_000];
    const jsonFile = join(temp, "cases.json");
    writeFileSync(jsonFile, JSON.stringify(oracleCases.map(available => ({kind: "jobs", available, cap, reserve, ceiling, maximum}))));
    const [oraclePath] = rows.find(([path]) => path.endsWith("🐍️oracle.py"))!;
    const oracle = Bun.spawnSync(["python3", "-I", join(stage, "tree", oraclePath), jsonFile], {stdout: "pipe", stderr: "pipe", cwd: temp});
    assert.equal(oracle.exitCode, 0, oracle.stderr.toString());
    assert.deepEqual(oracleCases.map(available => shard.brokenJobsV1(available ?? undefined)), JSON.parse(oracle.stdout.toString()));
    assert.equal(shard.brokenJobsV1(NaN), 0);
    assert.equal(shard.brokenJobsV1(Infinity), 0);

    const fleetRoot = join(temp, "fleet");
    for (const [origin, availableMegabytes] of [["known", 1_000_000], ["unknown", undefined]] as const) {
        const originDirectory = join(fleetRoot, ...policy.store.directory, origin);
        mkdirSync(originDirectory, {recursive: true});
        writeFileSync(join(originDirectory, policy.shard.readyFile), JSON.stringify({state: "ready", ready: true, updatedMs: now}));
        writeFileSync(join(originDirectory, policy.shard.memoryFile), JSON.stringify({atMs: now, level: "calm", host: {pressure: "normal", availableMegabytes}}));
    }
    values[setting] = undefined;
    const peers = shard.brokenPeersV1(fleetRoot, now, shard.brokenSelfV1("self"));
    const unknown = peers.find((item: {origin: string}) => item.origin === "unknown");
    const known = peers.find((item: {origin: string}) => item.origin === "known");
    const self = peers.find((item: {origin: string}) => item.origin === "self");
    assert.ok(known.idle);
    assert.equal(unknown.idle, false);
    assert.equal(unknown.why, "low-memory");
    assert.equal(Object.hasOwn(unknown, "availableMegabytes"), false);
    assert.equal(self.idle, false);
    assert.equal(Object.hasOwn(self, "availableMegabytes"), false);

    const root = join(temp, "work");
    mkdirSync(root);
    let snapshots = 0, compilers = 0, typechecks = 0;
    const base = {
        now: () => now,
        journal: () => ({events: [], fresh: [], cursor: {}}),
        index: () => ({byDirectory: new Map([["✏️s/a", "a"]]), dependencies: new Map()}),
        typescriptIndex: () => ({byDirectory: new Map(), dependencies: new Map()}),
        peers: () => [],
        boards: async () => [],
        publish: () => {},
        snapshot: async () => { snapshots++; return {root, digest: ""}; },
        check: async ({argv}: {argv: string[]}) => { compilers++; assert.equal(argv[argv.indexOf("--jobs") + 1], "1"); return {code: 0, stdout: "", stderr: ""}; },
        typecheck: async () => { typechecks++; return {code: 0, stdout: "", stderr: ""}; },
    };
    for (const freeMegabytes of [undefined, 0, minimum - 1]) {
        const idle = await sweep.brokenSweepOnceV1({root, store: join(temp, "empty-store"), origin: "self", full: true}, {
            ...base, self: {origin: "self", load: 0, cores: 4, ...freeMegabytes === undefined ? {} : {freeMegabytes}},
        });
        assert.equal(idle.mode, "idle");
        assert.ok(idle.deferred > 0);
        assert.ok(Object.hasOwn(idle.board.dirty, "(workspace)"));
    }
    assert.deepEqual([snapshots, compilers, typechecks], [0, 0, 0]);
    const admitted = await sweep.brokenSweepOnceV1({root, store: join(temp, "empty-store"), origin: "self", full: true}, {
        ...base, self: {origin: "self", load: 0, cores: 4, freeMegabytes: minimum},
    });
    assert.equal(admitted.mode, "workspace");
    assert.deepEqual([snapshots, compilers, typechecks], [1, 1, 0]);
    console.log("Pinned sampler and sweep passed: Python job oracle, unavailable and low-memory deferral, no snapshot/check start, one job at the threshold");
} finally {
    delete values[setting];
    rmSync(temp, {recursive: true, force: true});
}
