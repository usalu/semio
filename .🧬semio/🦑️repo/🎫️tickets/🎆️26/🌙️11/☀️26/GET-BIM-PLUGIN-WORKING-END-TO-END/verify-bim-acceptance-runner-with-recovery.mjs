import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {Database} from "bun:sqlite";

const hash = (value) => createHash("sha256").update(value).digest("hex");
function verified(path, digest) {
    const bytes = readFileSync(path);
    assert.equal(hash(bytes), digest, path);
    return bytes.toString();
}
const stage = join(import.meta.dir, "🗑️generated", "managed-recovery-candidate");
const manifest = verified(join(stage, "updates.json"), "b7cd745773be29b20b6f895d3dcb8a9b0cd0181b327d9b5e8795e6e624cd297c");
const overlays = new Map(JSON.parse(manifest).map(([file, current, previous, next]) => {
    verified(resolve(file), current);
    const contents = verified(join(stage, "tree", file), next);
    return [resolve(file), file.endsWith(".json") ? {contents: "export default " + JSON.stringify(JSON.parse(contents)) + ";", loader: "js"} : {contents, loader: file.endsWith(".mjs") ? "js" : "ts"}];
}));
const compilerEnvironmentRecovery = join(import.meta.dir, "🗑️generated", "compiler-environment-source-comparison");
const compilerEnvironmentManifest = verified(join(compilerEnvironmentRecovery, "updates.json"), "e3a3a9d6efd53dede2e681fb022af9b5cdbac66252744f429b1453d895b5e9af");
const [[compilerEnvironmentFile, environmentLive, environmentPreimage, environmentPostimage]] = JSON.parse(compilerEnvironmentManifest);
assert.equal(environmentLive, environmentPreimage);
const compilerEnvironmentPath = resolve(compilerEnvironmentFile);
verified(compilerEnvironmentPath, environmentLive);
overlays.set(compilerEnvironmentPath, {contents: verified(join(compilerEnvironmentRecovery, "tree", compilerEnvironmentFile), environmentPostimage), loader: "ts"});
const effectiveCompilerRecovery = join(import.meta.dir, "🗑️generated", "compiler-effective-target-flag-admission");
const effectiveCompilerManifest = verified(join(effectiveCompilerRecovery, "updates.json"), "4f745913629dd06a8d772470011b6fb1016577b0088fc7540e24a201e66fb0f1");
const effectiveCompilerRows = JSON.parse(effectiveCompilerManifest);
for (const [file, current, previous, next] of effectiveCompilerRows) {
    assert.equal(current, previous);
    const path = resolve(file);
    verified(path, current);
    const contents = verified(join(effectiveCompilerRecovery, "tree", file), next);
    overlays.set(path, file.endsWith(".json") ?
        {contents: "export default " + JSON.stringify(JSON.parse(contents)) + ";", loader: "js"} :
        {contents, loader: "ts"});
}
const effectiveCompilerPath = resolve(effectiveCompilerRows[2][0]);
const policyRoot = join(import.meta.dir, "🗑️generated", "git-private-boundary");
const policyPin = "8556782afe37cbf0dc53a5e5ca1dded464d79f52a35b69483b1d42d0d68e9a8b";
const policyFiles = JSON.parse(verified(join(policyRoot, "manifest.json"), policyPin));
const boundaryRow = policyFiles.find(({path}) => path.endsWith("/🚧️boundary/🟦️.ts"));
assert.ok(boundaryRow);
const boundary = resolve(boundaryRow.path);
verified(boundary, boundaryRow.preimage);
verified(join(boundary, "../🧬️schema/🔣️.json"), "80e60bd27535cfbf1af891fbbbadf7442e220d91783b2cda50fbb6798ef611d7");
overlays.set(boundary, {contents: verified(join(policyRoot, boundaryRow.file), boundaryRow.postimage), loader: "ts"});
const testFile = join(import.meta.dir, "bim-acceptance-runner.test.mjs");
const source = verified(testFile, "768140704d4ea7fbac872a4e9769c2efc69b78d498f9b0edff03646dee697618");
const registration = 'import { test } from "node:test";';
assert.equal(source.split(registration).length, 2);
const symbol = Symbol.for("semio.bim.acceptance.inline-tests");
const checks = [];
globalThis[symbol] = checks;
overlays.set(testFile, {
    contents: source.replace(registration, 'const test = (name, check) => globalThis[Symbol.for("semio.bim.acceptance.inline-tests")].push([name, check]);'),
    loader: "js",
});
const observed = new Set();
const escape = (path) => path.replace(/[.*+?^\${}()|[\]\\]/g, "\\$&");
const filter = new RegExp("^(?:" + [...overlays.keys()].map(escape).join("|") + ")$");
plugin({name: "exact-unpublished-recovery", setup(builder) {
    builder.onLoad({filter}, ({path}) => {
        const overlay = overlays.get(path);
        if (!overlay) throw Error("Unexpected overlay input " + path);
        observed.add(path);
        return overlay;
    });
}});
try {
    const {sameRepositoryCompilerEnvironmentV1} = await import(pathToFileURL(compilerEnvironmentPath).href);
    assert.ok(observed.has(compilerEnvironmentPath));
    const environmentCases = JSON.parse(verified(join(import.meta.dir, "compiler-environment-source-comparison-vectors.json"), "7de2a16e735970ea1b18c1e61c97a365d367574459d62ed97b7ccaaa4d8c7d37"));
    const sqlite = new Database(":memory:");
    try {
        const compare = sqlite.query(`WITH keys(key) AS (
          SELECT key FROM json_each(?1) UNION SELECT key FROM json_each(?2)
        ), flags(key) AS (
          SELECT key FROM keys
          WHERE key IN ('RUSTFLAGS','RUSTDOCFLAGS','CARGO_BUILD_RUSTFLAGS','CARGO_BUILD_RUSTDOCFLAGS','CARGO_ENCODED_RUSTFLAGS','CARGO_ENCODED_RUSTDOCFLAGS')
             OR EXISTS (SELECT 1 FROM (SELECT '_RUSTFLAGS' tail UNION SELECT '_RUSTDOCFLAGS') tails
                WHERE substr(key,1,13)='CARGO_TARGET_' AND substr(key,-length(tail))=tail
                  AND length(key)>13+length(tail) AND substr(key,14,length(key)-13-length(tail)) NOT GLOB '*[^A-Z0-9_]*')
        ) SELECT count(*) mismatches FROM flags
          LEFT JOIN json_each(?1) AS expected ON expected.key=flags.key
          LEFT JOIN json_each(?2) AS incoming ON incoming.key=flags.key
          WHERE expected.value IS NOT incoming.value`);
        for (const {name, issued, actual, equal} of environmentCases) {
            assert.equal(compare.get(JSON.stringify(issued), JSON.stringify(actual)).mismatches === 0, equal, name);
            assert.equal(sameRepositoryCompilerEnvironmentV1(issued, actual), equal, name);
        }
    } finally { sqlite.close(); }
    console.log(JSON.stringify({compilerEnvironmentVectors: environmentCases.length, failed: 0}));
    const {admitCargoEffectiveCompilerFlagsV1} = await import(pathToFileURL(effectiveCompilerPath).href);
    assert.ok(observed.has(effectiveCompilerPath));
    const linkerCases = JSON.parse(verified(join(import.meta.dir, "compiler-effective-target-flag-vectors.json"), "a66fbaf636c44cc3b1c0dd20188d9d135884f2c945499a49e4a6e35212df2417"));
    for (const {name, flags, receiver, target, source, override, accepted} of linkerCases) {
        const admit = () => admitCargoEffectiveCompilerFlagsV1(flags, receiver, target, source ?? undefined, override);
        if (accepted) assert.doesNotThrow(admit, name);
        else assert.throws(admit, error => error.code === "unowned-cargo-compiler-flag", name);
    }
    console.log(JSON.stringify({compilerEffectiveTargetVectors: linkerCases.length, failed: 0}));
    await import(pathToFileURL(testFile).href);
    assert.ok(observed.has(testFile));
    assert.equal(checks.length, 21);
    for (const [name, check] of checks) {
        assert.equal(check.length, 0, name);
        try {
            await check();
        } catch (error) {
            throw Error(name, {cause: error});
        }
    }
    const {gitSharedV1, gitPrivateV1} = await import(pathToFileURL(boundary).href);
    assert.ok(observed.has(boundary));
    for (const relative of [".git", ".git/HEAD", ".git/refs/heads/main", ".git/objects/pack/pack-test.pack"]) {
        assert.equal(gitSharedV1(relative), false);
        assert.equal(gitPrivateV1(relative), true);
    }
    console.log(JSON.stringify({assertionGroups: checks.length, failed: 0, compilerEnvironmentVectors: environmentCases.length, compilerEffectiveTargetVectors: linkerCases.length, recoveryModulesLoaded: observed.size - 2, boundaryPolicy: policyPin, registration: "sequential standalone"}));
} finally {
    delete globalThis[symbol];
}
