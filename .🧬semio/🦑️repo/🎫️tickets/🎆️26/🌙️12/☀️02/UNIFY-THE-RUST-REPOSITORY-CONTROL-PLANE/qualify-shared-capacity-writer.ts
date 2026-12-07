import {existsSync, mkdirSync, readFileSync, readdirSync, symlinkSync, unlinkSync} from "node:fs";
import {resolve, join, relative, isAbsolute} from "node:path";
import {strict as assert} from "node:assert";
import {withHostCapacityV1, newHostCapacityIdV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import schema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};

const [launcher, checkout, directory] = process.argv.slice(2).map(path => resolve(path));
const protocol = schema.definitions.Protocol.const;
const historyDirectory = join(directory, "machine");
const generated = join(import.meta.dir, "🗑️generated");
const historyRel = relative(generated, historyDirectory);
assert.ok(!isAbsolute(historyRel) && !historyRel.startsWith(".."));
const machineAlias = join(import.meta.dir, "m" + process.pid.toString(16).padStart(5,"0"));
assert.ok(machineAlias.length <= 120);
const kept = Object.fromEntries(Object.entries(process.env)
    .filter(([name]) => ![protocol.grantEnvironment, protocol.planEnvironment, protocol.handoverEnvironment,
        protocol.inheritEnvironment].some(key => key === name)));
const environment = {...kept, SEMIO_LANGUAGE:"en", SEMIO_WORKSPACE_ROOT:checkout,
    [protocol.directoryEnvironment]:directory, SEMIO_REPO_PROFILE:"1", SEMIO_MACHINE_STATE_DIRECTORY:machineAlias};
const id = newHostCapacityIdV1();
const control = {
    signal: AbortSignal.timeout(45_000),
    remainingMilliseconds: () => 45_000,
    publish: async () => {},
    yieldContinuation: async () => {},
};
const request = {id, operation:"tool-query", minimumJobs:1, preferredJobs:1,
    fixedMegabytes:128, perJobMegabytes:0, priority:"batch" as const, cpuPerJob:1};
const started = performance.now();
const sealedHistory = join(checkout, ".cache", "f", "runs");
const sealedRecords = () => existsSync(sealedHistory) ? readdirSync(sealedHistory).sort() : [];
const oldHistory = sealedRecords();

mkdirSync(historyDirectory, {recursive:true});
symlinkSync(historyDirectory, machineAlias, process.platform === "win32" ? "junction" : "dir");
try {
    const result = await withHostCapacityV1({
        directory, policy:readHostCapacityPolicyV1(policy.hostCapacity), request, control, environment,
        write: message => process.stderr.write(message + "\n"),
    }, async retained => {
        const path = join(directory, "grants", id + ".json");
        const grant = () => JSON.parse(readFileSync(path, "utf8"));
        const before = grant();
        assert.equal(before.id, id);
        assert.equal(before.revision, undefined);
        assert.equal(before.reservedMegabytes, retained.reservedMegabytes);
        const resident = new Set<string>();
        const observer = setInterval(() => {
            for (const name of readdirSync(join(directory, "grants"))) if (name.endsWith(".json")) resident.add(name);
        }, 2);
        const child = Bun.spawn([launcher, "--lang=en", "tools", "verify", "rust"],
            {cwd:checkout, env:environment, stdout:"pipe", stderr:"pipe", signal:control.signal});
        try {
            const [exit, stdout, stderr] = await Promise.all([child.exited, child.stdout.text(), child.stderr.text()]);
            assert.equal(exit, 0, stdout + stderr);
            assert.match(stderr, /tools\.verify\.native-version\.probe/);
            assert.doesNotMatch(stderr, /door\.runtime|source\.capture/);
            assert.match(stdout, /nightly-2026-07-20/);
            assert.equal(grant().pid, before.pid);
            assert.equal(grant().admittedAtMs, before.admittedAtMs);
            assert.equal(grant().reservedMegabytes, before.reservedMegabytes);
            assert.ok([...resident].some(name => name !== id + ".json"), JSON.stringify([...resident]));
            assert.deepEqual(readdirSync(join(directory, "grants")).filter(name => name.endsWith(".json")), [id + ".json"]);
            const history = join(historyDirectory, "f", "runs");
            const runFiles = existsSync(history) ? readdirSync(history).map(id => join(history,id,"run.json")) : [];
            const nativeRecord = runFiles.find(path => existsSync(path) && JSON.parse(readFileSync(path,"utf8")).pid === child.pid);
            assert.ok(nativeRecord);
            return {retainedMegabytes:before.reservedMegabytes, concurrentRecords:[...resident].sort(), nativeRecord, stdout, stderr};
        } finally { clearInterval(observer); }
    });
    assert.deepEqual(readdirSync(join(directory, "grants")), []);
    assert.deepEqual(readdirSync(join(directory, "queue")), []);
    assert.deepEqual(sealedRecords(), oldHistory);
    console.log(JSON.stringify({checkout, directory, ...result, elapsedMilliseconds:performance.now()-started}));
} finally { unlinkSync(machineAlias); }
