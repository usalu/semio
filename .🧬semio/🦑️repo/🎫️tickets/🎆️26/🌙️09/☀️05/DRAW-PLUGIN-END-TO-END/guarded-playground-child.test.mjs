import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";
import { test } from "bun:test";
import ts from "typescript";
import fixture from "./guarded-request-cases.json" with { type: "json" };

function staged(script, ...args) {
    const result = spawnSync(process.env.DRAW_PYTHON ?? "python3", [fileURLToPath(new URL(script, import.meta.url)), ...args], { encoding: "utf8" });
    assert.equal(result.status, 0, result.stderr);
    return result.stdout;
}
Bun.plugin({ name: "Guarded parser for child projection", setup(builder) {
    builder.onLoad({ filter: /📨️playground-request\/🟦️\.ts$/u }, () => ({
        contents: staged("./guarded-request-patch.py", "--parser"), loader: "ts",
    }));
    builder.onLoad({ filter: /🌱️birth\/🧬️schema\/🔣️\.json$/u }, () => ({
        contents: "export default " + staged("./guarded-request-patch.py", "--schema"), loader: "js",
    }));
} });
const parser = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts"));
const source = staged("./stage-guarded-child-dec12.py", "--source");
const parsed = ts.createSourceFile("cut.ts", source, ts.ScriptTarget.Latest, true);
const projectNode = parsed.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === "preparedPlaygroundChildArgumentsV1");
assert.ok(projectNode);
const javascript = ts.transpileModule(projectNode.getText(parsed).replace(/^export /u, "") + ";return preparedPlaygroundChildArgumentsV1;",
    { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
const project = new Function("rootDevPlaygroundRequestV1", "rootDevPlaygroundPreparedChildV1", javascript)(
    parser.rootDevPlaygroundRequestV1, parser.rootDevPlaygroundPreparedChildV1,
);

test("guarded parent passes only the ordinary cut option over an issued overlay demand", () => {
    const stage = resolve("stage-input"), digest = "a".repeat(64);
    for (const row of fixture.filter(row => row.valid)) {
        const argv = row.argv.map(word => word.replaceAll("$STAGE", stage).replaceAll("$HASH", digest));
        const before = [...argv];
        assert.throws(() => project(argv, false), /Issued guarded playground demand required/);
        const child = project(argv, true);
        assert.deepEqual(child, [...argv.slice(0, 5), "--source-cut"]);
        assert.deepEqual(argv, before);
        const request = parser.rootDevPlaygroundRequestV1(child);
        assert.equal(request?.sourceCut, true);
        assert.equal(request?.guardedStage, undefined);
        assert.ok(!child.includes(stage) && !child.includes(digest));
    }
});

test("ordinary and parent-pinned CAD children retain their existing argument semantics", () => {
    const plain = ["dev", "playground", "draw", "react", "prototype", "--source-cut"];
    assert.deepEqual(project(plain, false), plain);
    const cad = ["dev", "playground", "cad", "react", "prototype", "--published-emitter",
        ["a", "b", "c"].map(letter => letter.repeat(64)).join(":"), "--source-cut=" + "d".repeat(64)];
    assert.throws(() => project(cad, false), /Issued prepared CAD demand required/);
    assert.deepEqual(project(cad, true), [...cad.slice(0, 5), cad.at(-1)]);
});
