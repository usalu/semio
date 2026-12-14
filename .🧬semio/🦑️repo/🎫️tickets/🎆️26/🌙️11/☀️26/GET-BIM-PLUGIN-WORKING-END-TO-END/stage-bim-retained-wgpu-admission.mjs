import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";

const birth = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth";
const schemaPath = birth + "/🧬️schema/🔣️.json";
const fixturePath = birth + "/🧪️tests/🎮️cut-route.json";
const heldPath = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts";
const pins = [
    [schemaPath, "7de0b324ba4145602218f516558a40db9225ad9c60623b196754f14b67c1bef0"],
    [heldPath, "631183600c407f9f4d0803e1f5bb927b97e9d960e69503cb3f78e2971bdf9338"],
    [fixturePath, "fa0bacc38d6f102e68c6b5626cdb54596b26094142e497b27905e9a628999f6f"],
];
const hash = data => createHash("sha256").update(data).digest("hex");
function get(file, pin) {
    const bytes = fs.readFileSync(file);
    if (hash(bytes) !== pin) throw Error("Source preimage changed: " + file);
    return bytes.toString();
}
function replace(source, token, replacement) {
    if (source.split(token).length !== 2) throw Error("Expected one exact anchor: " + token);
    return source.replace(token, replacement);
}
function invariant(value, message) {
    if (!value) throw Error(message);
}

const [originalSchema, originalHeld, originalFixture] = pins.map(([file, pin]) => get(file, pin));
const schema = replace(originalSchema,
    '"properties": {"variant": {"enum": ["generation3d", "raster"]}}',
    '"properties": {"variant": {"enum": ["generation3d", "raster", "bim"]}}');
const held = replace(originalHeld,
    '(request.variant==="generation3d"||request.variant==="raster")&&request.renderer==="wgpu"',
    'request.renderer==="wgpu"');

const frontier = "a".repeat(64);
const prefix = ["dev", "playground", "bim", "wgpu"];
const request = { variant: "bim", renderer: "wgpu", profile: "prototype", sourceCut: true };
const cases = [
    { argv: [...prefix, "prototype", "--source-cut"], cut: true, request },
    { argv: [...prefix, "prototype", "--source-cut=" + frontier], cut: true, request: { ...request, sourceCutDigest: frontier } },
    { argv: [...prefix, "release", "--source-cut=" + frontier], cut: null, request: { ...request, profile: "release", sourceCutDigest: frontier } },
];
const fixture = JSON.parse(originalFixture);
for (const row of cases) {
    const index = fixture.cases.findIndex(existing => JSON.stringify(existing.argv) === JSON.stringify(row.argv));
    if (index >= 0) {
        invariant(fixture.cases[index].cut === null, "Previous BIM WGPU case changed");
        fixture.cases[index] = row;
    } else {
        fixture.cases.push(row);
    }
}
const updatedFixture = JSON.stringify(fixture) + "\n";

const { default: Ajv } = await import(Bun.resolveSync("ajv", process.cwd()));
const { default: ts } = await import(Bun.resolveSync("typescript", process.cwd()));
const rootRequestPath = path.resolve(birth, "📨️playground-request/🟦️.ts");
const validatorPath = path.resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts");
const { validateJsonSchemaSubset } = await import(validatorPath);
const { sourceCutOptionV1 } = await import(path.resolve(birth, "📸️cut-flag/🟦️.ts"));

function functionBody(source, name) {
    const tree = ts.createSourceFile("fixture.ts", source, ts.ScriptTarget.Latest, true);
    invariant(tree.parseDiagnostics.length === 0, "TypeScript parse error");
    const node = tree.statements.find(value => ts.isFunctionDeclaration(value) && value.name?.text === name);
    invariant(node, "Missing authoritative function " + name);
    return ts.transpileModule(node.getText(tree).replace(/^export /, ""), { compilerOptions: { target: ts.ScriptTarget.ESNext } }).outputText;
}
const parseBody = functionBody(fs.readFileSync(rootRequestPath, "utf8"), "rootDevPlaygroundRequestV1");
const parser = new Function("schema", "validateJsonSchemaSubset", "sourceCutOptionV1",
    parseBody + "\nreturn rootDevPlaygroundRequestV1;");
const oldParser = parser(JSON.parse(originalSchema), validateJsonSchemaSubset, sourceCutOptionV1);
const newParser = parser(JSON.parse(schema), validateJsonSchemaSubset, sourceCutOptionV1);
const spec = JSON.parse(schema).$defs;
const admit = new Ajv({ strict: false }).compile({ ...spec.PlaygroundRequest, $defs: spec });
for (const row of cases) {
    invariant(oldParser(row.argv) === null, "Old root parser admitted held BIM WGPU");
    const result = newParser(row.argv);
    invariant((result?.sourceCut ?? null) === row.cut, "Candidate root parser disagrees with fixture");
    invariant(admit(row.request) === (row.cut === true), "Independent schema validator disagrees with fixture");
    if (row.cut) invariant(result.sourceCutDigest === row.request.sourceCutDigest, "Exact cut digest was lost");
}

for (const row of fixture.cases) {
    const actual = newParser(row.argv);
    invariant((actual ? actual.sourceCut === true : null) === row.cut, "Existing root request fixture changed");
    if (row.request !== undefined) {
        invariant(admit(row.request) === (row.cut === true), "Independent validator disagrees with existing fixture");
    }
}

const rendererModule = path.resolve(birth, "../🎮️playground/🧊️wgpu/📋️selection/🟦️.ts");
const { preparedWgpuCargoSelectionV1 } = await import(rendererModule);
const renderer = preparedWgpuCargoSelectionV1();
const key = (manifest, packages) => JSON.stringify([manifest, [...packages].sort()]);
const owner = key(renderer.manifest, renderer.packages);
function heldFunction(text, selectedRequest) {
    const code = functionBody(text, "withPreparedComponentCutV1");
    return new Function("requireIssuedResourceControlInvocationV1", "readNativeCallerAuthorityV1",
        "requireOwnedPlaygroundSourceCutV1", "requireOwnedPlaygroundSourceCutRequestV1",
        "componentSnapshotPlanV1", "key", "relative", "sep", "preparedWgpuCargoSelectionV1",
        "descriptorEmitterPreparedSelectionV1", "preparedRendererRequestV1", "check", "scopes",
        code + "\nreturn withPreparedComponentCutV1;"
    )(
        () => {}, () => ({ repositoryRoot: process.cwd(), original: { buildMode: "prototype" } }),
        () => ({ sourceRoot: process.cwd() }), () => selectedRequest, () => ({ passes: [] }),
        key, path.relative, path.sep, preparedWgpuCargoSelectionV1, () => undefined, () => false,
        scope => invariant(JSON.stringify(scope.expected) === JSON.stringify(scope.held), "Held batch differs from requested renderer"),
        new WeakMap(),
    );
}
const call = (admit, rows) => admit({}, {}, {}, rows, new Set(["bim"]), async () => "complete");
for (const row of cases.filter(row => row.cut)) {
    const selected = newParser(row.argv);
    invariant(await call(heldFunction(held, selected), [owner]) === "complete", "Candidate held proof dropped WGPU owner");
    for (const [candidate, expected] of [[originalHeld, [owner]], [held, []]]) {
        let rejected = false;
        try { await call(heldFunction(candidate, selected), expected); } catch { rejected = true; }
        invariant(rejected, "Held proof accepted incomplete or incompatible owner list");
    }
}
invariant(await call(heldFunction(held, { ...request, renderer: "react" }), []) === "complete",
    "React path unexpectedly requires WGPU owner");

const target = path.join(import.meta.dir, "🗑️generated", "bim-retained-wgpu-admission-stage");
fs.mkdirSync(path.join(target, "objects"), { recursive: true });
function retain(file, bytes) {
    if (fs.existsSync(file)) {
        invariant(fs.readFileSync(file, "utf8") === bytes, "Existing stage differs: " + file);
    } else {
        fs.writeFileSync(file, bytes, { flag: "wx" });
    }
}
const rows = pins.map(([file, preimage], index) => {
    const next = [schema, held, updatedFixture][index];
    const previous = get(file, preimage);
    const digest = hash(next);
    for (const [key, body] of [[preimage, previous], [digest, next]]) {
        retain(path.join(target, "objects", key), body);
    }
    return [file, preimage, preimage, digest];
});
const manifest = JSON.stringify(rows) + "\n";
retain(path.join(target, "updates.json"), manifest);
console.log(JSON.stringify({ cases: fixture.cases.length, changed: cases.length, compared: ["root parser", "Ajv", "held owner selection"], manifest: hash(manifest) }));
