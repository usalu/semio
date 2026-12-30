import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile, mkdir, writeFile, unlink, rmdir } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = process.cwd();
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = resolve(ticket, "🗑️generated");
const fixturePath = resolve(root, "🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🔁️host-effect-invocation/🔣️.json");
const hostPath = resolve(root, "🧰️framework/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts");
const require = createRequire(resolve(root, "package.json"));
const ts = require("typescript");
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
const source = ts.createSourceFile(hostPath, await readFile(hostPath, "utf8"), ts.ScriptTarget.Latest, true);
const names = ["resolveProgramCommandAddressV1", "hostEffectInvocationV1"];
const declarations = source.statements.filter((item) => ts.isFunctionDeclaration(item) && names.includes(item.name?.text));
assert.equal(declarations.length, names.length);
const javascript = ts.transpileModule(declarations.map((item) => item.getText(source).replace(/^export /, "")).join("\n"), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;
await mkdir(generated, { recursive: true });
try {
  const modulePath = resolve(generated, "find-host.mjs");
  await writeFile(modulePath, javascript + "\nexport { resolveProgramCommandAddressV1, hostEffectInvocationV1 };\n");
  const host = await import(pathToFileURL(modulePath).href);
  const rows = fixture.cases.filter((row) => row.why.startsWith("An app-owned Find continuation remains"));
  assert.equal(rows.length, 3);
  for (const row of rows) {
    const scope = { ...fixture.scope, ...row.scope };
    const target = { pluginId: scope.pluginId, app: { id: scope.appId, commands: row.appCommandIds.map((id) => ({ id })), modes: [] }, activeModeId: scope.modeId };
    const command = host.resolveProgramCommandAddressV1(target, row.action);
    assert.deepEqual(host.hostEffectInvocationV1(scope, command, row.action, row.args, row.windowInstances), row.expect, row.why);
  }
  console.log("Find host routing: 3 scenarios passed");
} finally {
  await unlink(resolve(generated, "find-host.mjs")).catch(() => {});
  await rmdir(generated).catch(() => {});
}
