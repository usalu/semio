import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import Ajv from "ajv";
import { test } from "bun:test";

const modulePath = resolve(process.env.DRAW_LAND_GENERATION_SOURCE);
const generator = fileURLToPath(new URL("./stage-land-generation-dec12.py", import.meta.url));
const body = flag => {
    const result = spawnSync(process.env.DRAW_PYTHON ?? "python3", [generator, modulePath.slice(process.cwd().length + 1), flag], { encoding: "utf8" });
    if (result.status !== 0) throw new Error(result.stderr);
    return result.stdout;
};
const contract = body("--schema");
Bun.plugin({
    name: "Guarded stage-generation implementation",
    setup(builder) {
        builder.onLoad({ filter: /🚉️land\/🟦️\.ts$/u }, ({ path }) => {
            if (path !== modulePath) return;
            const contents = body("--source").replace(
                'import schema from "./🧬️schema/🔣️.json" with {type:"json"};',
                "const schema = " + contract + ";",
            );
            assert.ok(contents.includes("const schema = "));
            return { contents, loader: "ts" };
        });
    },
});
const land = await import(pathToFileURL(modulePath).href);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const physical = fileURLToPath(new URL(
    "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts", import.meta.url,
));

function probeWriter(stage) {
    const probe = 'import {pathToFileURL} from "node:url"; const m=await import(pathToFileURL(process.argv[1]).href); const lock=m.preparePersistentPhysicalLockV1(process.argv[2]); try { console.log(lock.tryLock() ? "stage-lock=acquired" : "stage-lock=busy"); } finally {lock.close();}';
    const run = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", "-e", probe, physical, join(stage, ".land-writer")],
        { encoding: "utf8", timeout: 10000 });
    assert.equal(run.status, 0, run.stderr || run.stdout);
    return run.stdout.split("\n").find(line => line.startsWith("stage-lock="));
}

function fixture(run) {
    const folder = mkdtempSync(join(generated, "lg-"));
    try {
        const workspace = join(folder, "workspace"), other = join(folder, "foreign"), stage = join(folder, "stage");
        for (const root of [workspace, other]) {
            mkdirSync(root);
            writeFileSync(join(root, "a.txt"), "base");
            writeFileSync(join(root, "gone.txt"), "remove");
        }
        land.landCheckoutV1(workspace, stage, ["a.txt", "add.txt"], { lane: "agent", title: "Test stage generation" }, workspace);
        land.landDeleteV1(workspace, stage, ["gone.txt"], workspace);
        writeFileSync(join(stage, "tree", "a.txt"), "changed");
        writeFileSync(join(stage, "tree", "add.txt"), "added");
        run(workspace, other, stage);
    } finally { rmSync(folder, { recursive: true, force: true }); }
}

test("cooperating stage writers serialize and pin an exact workspace-bound generation", () => fixture((workspace, other, stage) => {
    const validate = new Ajv({ strict: false }).compile({ ...JSON.parse(contract), $ref: "#/definitions/Stage" });
    assert.ok(validate(JSON.parse(readFileSync(join(stage, "stage.json"), "utf8"))));
    const captured = land.landStageGenerationV1(workspace, stage, undefined);
    assert.deepEqual(captured.edits.map(edit => [edit.path, edit.bytes === null ? null : Buffer.from(edit.bytes).toString()]),
        [["a.txt", "changed"], ["add.txt", "added"], ["gone.txt", null]]);
    assert.deepEqual(land.landStageGenerationV1(workspace, stage, captured.digest), captured);
    assert.throws(() => land.landStageGenerationV1(other, stage, captured.digest), /workspace/);
    assert.throws(() => land.landCheckoutV1(other, stage, ["a.txt"], { lane: "", title: "" }, other), /workspace/);
    land.withLandStageWriterV1(stage, () => {
        assert.throws(() => land.landDeleteV1(workspace, stage, ["a.txt"], workspace), /busy/);
        assert.throws(() => land.landStageGenerationV1(workspace, stage, captured.digest), /busy/);
        assert.equal(probeWriter(stage), "stage-lock=busy");
        const isolated = join(stage, "..", "other-stage");
        land.landCheckoutV1(workspace, isolated, ["a.txt"], { lane: "agent", title: "Separate stage" }, workspace);
    });
    assert.equal(probeWriter(stage), "stage-lock=acquired");
    writeFileSync(join(stage, "tree", "a.txt"), "later edit");
    assert.throws(() => land.landStageGenerationV1(workspace, stage, captured.digest), /pinned digest/);
    assert.equal(Buffer.from(captured.edits[0].bytes).toString(), "changed");
    assert.equal(readFileSync(join(workspace, "a.txt"), "utf8"), "base");
}), 25000);

test("a guarded generation refuses untracked files, symlinks, oversized reads and changed modes", () => fixture((workspace, _other, stage) => {
    const expected = land.landStageGenerationV1(workspace, stage, undefined).digest;
    const tree = join(stage, "tree"), untracked = join(tree, "extra");
    writeFileSync(untracked, "untracked");
    assert.throws(() => land.landStageGenerationV1(workspace, stage, expected), /inventory/);
    rmSync(untracked);
    const altered = join(tree, "a.txt");
    if (process.platform !== "win32") {
        chmodSync(altered, 0o755);
        assert.throws(() => land.landStageGenerationV1(workspace, stage, expected), /pinned digest/);
        chmodSync(altered, 0o644);
    }
    const policy = land.readLandPolicyV1();
    assert.throws(() => land.landStageGenerationV1(workspace, stage, expected, {
        ...policy, limits: { ...policy.limits, maximumBytes: 2 },
    }), /Bounded physical stage payload/);
    if (process.platform !== "win32") {
        rmSync(altered);
        symlinkSync(join(workspace, "a.txt"), altered);
        assert.throws(() => land.landStageGenerationV1(workspace, stage, expected), /inventory/);
    }
}));
