import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { test } from "bun:test";

const framework = new URL("../../../../../../../🧰️framework/", import.meta.url);
const library = new URL("🛍️products/🦑️repo/🔨️modules/📚️library/", framework);
const owner = new URL("🎛️commands/🛠️dev/📸️cut/🟦️.ts", library);
const parser = new URL("🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts", library);
const checkout = new URL("🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts", framework);
const landPath = new URL("🏗️build/🚉️land/🟦️.ts", library);
const generator = fileURLToPath(new URL("./stage-playground-pinned-generation-dec12.py", import.meta.url));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const parsedPeer = await readFile(join(generated, "playground-request-peer.ts"), "utf8");
const sha = value => createHash("sha256").update(value).digest("hex");
assert.equal(sha(parsedPeer), "6fe6f229ffa3da1c41cd96a536cfbd96bd52499144c91e058b96391217cc79fe");
const body = key => {
    const options = process.env.DRAW_PINNED_GENERATION_PEER === "1" ? [key, "--peer"] : [key];
    const result = spawnSync(process.env.DRAW_PYTHON ?? "python3", [generator, ...options], { encoding: "utf8" });
    if (result.status !== 0) throw new Error(result.stderr);
    return result.stdout;
};
const contract = body("schema");
const replacements = new Map([
    [fileURLToPath(owner), body("playground")], [fileURLToPath(parser), parsedPeer],
    [fileURLToPath(checkout), body("checkout")],
    [fileURLToPath(landPath), body("land").replace(
        'import schema from "./🧬️schema/🔣️.json" with {type:"json"};', "const schema = " + contract + ";",
    )],
]);
Bun.plugin({
    name: "Guarded playground owner",
    setup(builder) {
        for (const [path, contents] of replacements)
            builder.onLoad({ filter: new RegExp("^" + RegExp.escape(path) + "$", "u") }, () => ({ contents, loader: "ts" }));
    },
});
const { withOwnedPlaygroundStageV1, withOwnedGuardedPlaygroundPreparedCutV1, requireOwnedPlaygroundStageV1 } = await import(owner.href);
const { checkoutSnapshotProtocolV1, requireCheckoutSnapshotRootV1, retireCheckoutSnapshotV1,
    verifyCheckoutSnapshotV1, withGuardedCheckoutEditsV1 } = await import(checkout.href);
const { checkoutSnapshotShortBaseV1 } = await import(new URL("🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts", framework).href);
const { landCheckoutV1, landStageGenerationV1, withLandStageWriterV1 } = await import(landPath.href);
const { createNativeBuildCallerCapabilitiesV1 } = await import(new URL("🏗️build/📥️caller/🟦️.ts", library).href);
const { createScriptProcessEnvelope, withScriptProcessEnvelope, createIssuedResourceControlV1 } = await import(
    new URL("🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts", framework).href
);
const { nativeCallerPhaseV1 } = await import(new URL("⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts", library).href);
const { cargoPreparationControlV1 } = await import(new URL("⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts", library).href);
const { withPreparedCargoDependencyBatchV1, requireHeldCargoPreparationV1 } = await import(new URL("🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts", library).href);

test("the pinned generation reaches its owned Cargo preparation and survives a later stage edit", async () => {
    const folder = await mkdtemp(join(generated, "pc-"));
    const workspace = join(folder, "workspace"), stage = join(folder, "stage");
    const storage = { version: 1, directory: join(folder, "cache"), leaseDirectory: join(folder, "leases"), program: join(folder, "program.ts") };
    const manifest = '[package]\nname="base"\nversion="0.1.0"\n[lib]\npath="lib.rs"\n';
    const selected = manifest.replace('name="base"', 'name="pinned"');
    const liveLock = 'version = 4\n\n[[package]]\nname = "base"\nversion = "0.1.0"\n';
    const lock = liveLock.replace('name = "base"', 'name = "pinned"');
    const argv = ["dev", "playground", "draw", "react", "prototype", "--source-cut"];
    try {
        await mkdir(join(workspace, "kernel"), { recursive: true });
        await mkdir(storage.directory);
        await mkdir(storage.leaseDirectory);
        await writeFile(join(workspace, "Cargo.toml"), '[workspace]\nresolver="2"\nmembers=["kernel"]\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nowner-manifests=["*/Cargo.toml"]\nmember-manifests=["kernel/Cargo.toml"]\n');
        await writeFile(join(workspace, "Cargo.lock"), liveLock);
        await writeFile(join(workspace, "kernel", "Cargo.toml"), manifest);
        await writeFile(join(workspace, "kernel", "lib.rs"), "pub fn base() {}\n");
        const policy = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching");
        await mkdir(policy, { recursive: true });
        await writeFile(join(policy, "🔣️policy.json"), JSON.stringify({ generatedDirectories: [] }));
        landCheckoutV1(workspace, stage, ["kernel/Cargo.toml", "Cargo.lock"], { lane: "agent", title: "Pinned manifest" }, workspace);
        await writeFile(join(stage, "tree", "Cargo.lock"), lock);
        await writeFile(join(stage, "tree", "kernel", "Cargo.toml"), selected);
        const digest = landStageGenerationV1(workspace, stage, undefined).digest;
        const request = { root: workspace, directory: stage, digest };
        const capabilities = createNativeBuildCallerCapabilitiesV1(workspace, argv, "nx", { SEMIO_BUILD_MODE: "prototype" });
        let token;
        await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "stage-test", maximumElapsedMilliseconds: 60000 }, capabilities, Date.now()), async invocation => {
            const control = createIssuedResourceControlV1(invocation, "stage-test", 0);
            await withOwnedPlaygroundStageV1(workspace, invocation, argv, control, request, async held => {
                token = held;
                await writeFile(join(stage, "tree", "kernel", "Cargo.toml"), manifest);
                const cut = await withOwnedGuardedPlaygroundPreparedCutV1(workspace, invocation, argv, control, held,
                    async (phaseControl, candidate, capture) => {
                        const phase = nativeCallerPhaseV1(invocation, workspace, phaseControl);
                        if (process.env.SEMIO_GUARDED_METADATA_WITNESS === "1") {
                            const { stdout } = await promisify(execFile)("repo", [
                                "tools", "exec", "--light", "--cwd=" + candidate.root, "cargo", "--",
                                "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1",
                            ], {
                                env: { ...process.env, RUSTUP_TOOLCHAIN: "nightly-2026-07-20" },
                                signal: AbortSignal.any([phaseControl.signal, AbortSignal.timeout(45000)]),
                                maxBuffer: 4 * 1024 * 1024,
                            });
                            const line = stdout.split("\n").find(row => row.startsWith("{") && row.includes('"packages"'));
                            assert.ok(line, "Cargo metadata JSON required");
                            const metadata = JSON.parse(line);
                            assert.equal(metadata.workspace_root, candidate.root);
                            assert.deepEqual(metadata.packages.map(pkg => pkg.name), ["pinned"]);
                            assert.equal(await readFile(join(candidate.root, "Cargo.lock"), "utf8"), lock);
                        }
                        return withPreparedCargoDependencyBatchV1(storage, candidate.root, [{ manifest: "Cargo.toml", packages: ["pinned"] }], phase.leaseControl,
                            async (_args, cwd) => {
                                assert.equal(cwd, candidate.root);
                                assert.equal(await readFile(join(cwd, "kernel", "Cargo.toml"), "utf8"), selected);
                                assert.equal(await readFile(join(cwd, "Cargo.lock"), "utf8"), lock);
                            }, async () => "fixture", cargoPreparationControlV1(phase), async (held, batch) => {
                                assert.equal(requireHeldCargoPreparationV1(held[0], phase.leaseControl).lock.sha256, sha(lock));
                                await capture(held, batch, phase.leaseControl);
                                return candidate.digest;
                            });
                    }, async (cut, _lease, proof) => {
                        assert.equal(cut.sourceDigest, proof);
                        return await readFile(join(cut.sourceRoot, "kernel", "Cargo.toml"), "utf8");
                    });
                assert.equal(cut, selected);
            });
            assert.throws(() => requireOwnedPlaygroundStageV1(workspace, invocation, argv, control, token), /Exact original playground stage/);
        });
        assert.throws(() => landStageGenerationV1(workspace, stage, digest), /pinned digest/);
        assert.equal(await readFile(join(workspace, "kernel", "Cargo.toml"), "utf8"), manifest);
        assert.equal(await readFile(join(workspace, "Cargo.lock"), "utf8"), liveLock);
    } finally {
        const base = checkoutSnapshotShortBaseV1(workspace);
        for (const id of await readdir(base).catch(() => [])) {
            const root = join(base, id);
            const receipt = await readFile(join(root, checkoutSnapshotProtocolV1().receiptName), "utf8").catch(() => "{}");
            if (JSON.parse(receipt).origin !== workspace) continue;
            await requireCheckoutSnapshotRootV1(root, workspace);
            await retireCheckoutSnapshotV1({ workspace, id });
        }
        await rm(folder, { recursive: true, force: true });
    }
}, 65000);

test.skipIf(process.env.DRAW_REAL_STAGE_WITNESS !== "1")("the physical checkout owner seals the exact Draw proposal paths", async () => {
    const workspace = process.cwd();
    const archive = join(generated, "draw-vector-phase-frames-3cde7d2fd0f7.zip");
    const probe = 'import base64,hashlib,json,sys,zipfile; p=sys.argv[1]; assert hashlib.sha256(open(p,"rb").read()).hexdigest()=="147ab4e80052bf4ffb0e30037a282a97990be9eacea58af27e7999b2befaf1ad"; z=zipfile.ZipFile(p); m=json.loads(z.read("stage.json")); assert not m["deletes"]; print(json.dumps({"bases":m["bases"],"tree":{p:base64.b64encode(z.read("tree/"+p)).decode() for p in m["bases"]}}))';
    const encoded = spawnSync(process.env.DRAW_PYTHON ?? "python3", ["-c", probe, archive], { encoding: "utf8", maxBuffer: 4 * 1024 * 1024 });
    assert.equal(encoded.status, 0, encoded.stderr);
    const { bases, tree } = JSON.parse(encoded.stdout);
    const paths = Object.keys(bases);
    const folder = await mkdtemp(join(generated, "draw-cut-"));
    const stage = join(folder, "stage");
    const environment = { ...process.env, SEMIO_LAND_CACHE: join(folder, "cache"), SEMIO_LANGUAGE: "en" };
    const isolated = checkoutSnapshotShortBaseV1(workspace, environment);
    try {
        await assert.rejects(readdir(isolated), { code: "ENOENT" });
        const draft = landCheckoutV1(workspace, stage, paths, { lane: "agent", title: "Draw mounted source proposal" }, workspace);
        assert.deepEqual(draft.stage.bases, bases);
        withLandStageWriterV1(stage, root => {
            for (const [path, content] of Object.entries(tree)) {
                const file = join(root, "tree", path);
                mkdirSync(dirname(file), { recursive: true });
                writeFileSync(file, Buffer.from(content, "base64"));
            }
        });
        const digest = landStageGenerationV1(workspace, stage, undefined).digest;
        const captured = landStageGenerationV1(workspace, stage, digest);
        assert.deepEqual(captured.edits.map(edit => edit.path).sort(), paths.sort());
        const argv = ["dev", "playground", "draw", "react", "prototype", "--source-cut"];
        const capabilities = createNativeBuildCallerCapabilitiesV1(workspace, argv, "nx", { SEMIO_BUILD_MODE: "prototype" });
        await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "draw-stage-test", maximumElapsedMilliseconds: 30000 }, capabilities, Date.now()), async invocation => {
            const control = createIssuedResourceControlV1(invocation, "draw-stage-test", 0);
            await withGuardedCheckoutEditsV1({
                workspace, entries: [...new Set(paths.map(path => path.split("/")[0]))], closure: paths,
                environment, state: join(folder, "state"),
                retention: { minimumFreeBytes: 0 },
            }, control, captured.edits, async (candidate, base) => {
                assert.equal(candidate.origin, workspace);
                assert.equal(candidate.files, paths.length);
                assert.equal(base.files, paths.filter(path => bases[path] !== null).length);
                assert.notEqual(candidate.digest, base.digest);
                const verified = await verifyCheckoutSnapshotV1(candidate.root, { strictLinks: true, immutableFiles: true });
                assert.deepEqual([verified.ok, verified.digest, verified.extra.length], [true, candidate.digest, 0]);
                for (const path of paths) {
                    const expected = Buffer.from(tree[path], "base64");
                    assert.deepEqual(await readFile(join(candidate.root, path)), expected);
                    if (bases[path] !== null)
                        assert.equal(sha(await readFile(join(base.root, path))), bases[path]);
                }
                console.log(`Sealed ${paths.length} exact Draw paths with stage digest ${digest} and source digest ${candidate.digest}`);
            });
        });
    } finally {
        for (const id of await readdir(isolated).catch(() => [])) {
            if (!/^[a-f0-9]{12}$/u.test(id)) continue;
            await requireCheckoutSnapshotRootV1(join(isolated, id), workspace, environment);
            await retireCheckoutSnapshotV1({ workspace, id, environment });
        }
        await rm(folder, { recursive: true, force: true });
    }
}, 35000);
