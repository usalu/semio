import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "bun:test";

const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const extract = `
import hashlib,json,sys,zipfile
from pathlib import Path
g=Path(sys.argv[1])
with zipfile.ZipFile(g/'guarded-draw-driver-dec12.zip') as archive:
    files={p.removeprefix('tree/'):archive.read(p).decode() for p in archive.namelist() if p.startswith('tree/')}
with zipfile.ZipFile(g/'guarded-draw-driver-peer-inputs-dec12.zip') as archive:
    m=json.loads(archive.read('manifest.json'))
    for path in m['live']:
        peer=m['entries'][path]['sha256']
        for event in sorted(m['matches'],key=lambda item:item['hlc']):
            if event['path']==path:
                assert event['operation']=='put'
                peer=event['sha256']
        body=archive.read('peer/'+peer)
        assert hashlib.sha256(body).hexdigest()==peer
        files[path]=body.decode()
print(json.dumps(files,ensure_ascii=False))
`;
const paths = (() => {
    const staged = process.env.DRAW_ASSEMBLY_SOURCE_MAP;
    if (staged) return JSON.parse(readFileSync(staged, "utf8"));
    const taken = spawnSync(process.env.DRAW_PYTHON ?? "python3", ["-c", extract, generated], {
        encoding: "utf8", maxBuffer: 8 * 1024 * 1024,
    });
    assert.equal(taken.status, 0, taken.stderr);
    return JSON.parse(taken.stdout);
})();
Bun.plugin({ name: "Guarded Draw stage assembly", setup(builder) {
    for (const [file, contents] of Object.entries(paths)) {
        const filter = new RegExp("^" + RegExp.escape(resolve(file)) + "$", "u");
        builder.onLoad({ filter }, () => file.endsWith(".json")
            ? { contents: "export default " + contents, loader: "js" }
            : { contents, loader: "ts" });
    }
} });
const base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const dev = base + "🎛️commands/🛠️dev/";

test("the assembled sources issue a pinned parent and the exact projected child", async () => {
    const parser = await import(resolve(dev + "🌱️birth/📨️playground-request/🟦️.ts"));
    const birth = await import(resolve(dev + "🌱️birth/🟦️.ts"));
    const cut = await import(resolve(dev + "📸️cut/🟦️.ts"));
    const dispatch = await import(resolve(dev + "🟦️.ts"));
    const prepared = await import(resolve(dev + "🎮️playground/📸️prepared/🟦️.ts"));
    const policy = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/📋️held-policy.ts"));
    assert.equal(typeof prepared.withPreparedPlaygroundCutChildV1, "function");
    const routing = await import(resolve("🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
    const caller = await import(resolve(base + "🏗️build/📥️caller/🟦️.ts"));
    const workspace = process.cwd();
    for (const variant of ["draw", "s"]) {
        const argv = ["dev", "playground", variant, "react", "prototype", "--guarded-stage",
            resolve("stage-input"), "--guarded-stage-digest", "a".repeat(64), "--source-cut"];
        const request = parser.rootDevPlaygroundRequestV1(argv);
        assert.equal(request.guardedStage.digest, "a".repeat(64));
        const original = await birth.rootDevPlaygroundFreshCapabilitiesV1(workspace, argv, { SEMIO_BUILD_MODE: "prototype" });
        assert.throws(() => dispatch.requireGuardedPlaygroundParentV1(request, resolve("elsewhere"), workspace), /original workspace/);
        dispatch.requireGuardedPlaygroundParentV1(request, workspace, workspace);
        assert.throws(() => cut.preparedPlaygroundChildArgumentsV1(argv, false), /Issued guarded/);
        const child = cut.preparedPlaygroundChildArgumentsV1(argv, true);
        assert.deepEqual(child, [...argv.slice(0, 5), "--source-cut"]);
        assert.deepEqual(original.launches, [["repo", ...argv], ["repo", ...child]]);
        const envelope = routing.createScriptProcessEnvelope({
            version: 1, owner: "guarded-draw-assembly", maximumElapsedMilliseconds: 10_000,
        }, original, Date.now());
        await routing.withScriptProcessEnvelope(envelope, invocation => {
            assert.equal(caller.readOwnedBuildInvocationV1(workspace, invocation, child).buildMode, "prototype");
            assert.throws(() => caller.readOwnedBuildInvocationV1(workspace, invocation, [...child, "--other"]));
        });
    }
    assert.equal(policy.preparedBootCompleteV1("draw", 1), false);
    assert.equal(policy.preparedActivationCompleteV1("draw", ["draw"], ["draw"], ["draw"], ["stale"]), false);
    assert.equal(policy.preparedActivationCompleteV1("draw", ["draw"], ["draw"], ["draw"], ["current"]), true);
});
