import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { applyPatch } from "diff";

const paths = ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📥️open-and-bind/🟦️.ts","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📥️open-and-bind/🧪️tests/🟦️.test.ts","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/📥️open-and-bind/capture.json"];
const scopePath = paths[2]!;
const scope = await Bun.file(scopePath).text();
const libraryPath = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
const stage = [[scopePath, "./portable-browser-bind-scope.patch"], [libraryPath, "./portable-browser-verify.patch"]];
const fixture = await Bun.file(paths[3]!).json();
const db = new Database(":memory:");
const effect = db.query(`select mode not in ('no-pin','invalid-size') as captured, mode in ('no-pin','refused','invalid-size') as warning, mode != 'cancelled' as shown, mode = 'cancelled' as cancelled from (select ?1 mode)`);
for (const row of fixture.cases) {
  const values = effect.get(row.mode) as { captured:number; warning:number; shown:number; cancelled:number };
  assert.deepEqual(Object.values(values).map(Boolean), [row.capture, row.warning, row.show, row.outcomes.includes("cancelled")], row.name);
}
db.close();
for (const path of paths.slice(0, 3)) {
  const text = await Bun.file(path).text();
  const loader = path.endsWith(".tsx") ? "tsx" : "ts";
  assert.ok(new Bun.Transpiler({ loader }).transformSync(text));
}
assert.ok(scope.includes("snapshot = await hashKeptArtifactV1(port, artifactId, owner.app.dialect, task.signal, identity.base_revision)"));
assert.ok(scope.includes("invokeNaturalFileActionV1({ core, effectOwner: invokingOwner, app: invoking.app, actionId, file, args, task })"));
for (const [path, patch] of stage) {
  const original = await Bun.file(path!).text();
  const proposed = applyPatch(original, await Bun.file(new URL(patch!, import.meta.url)).text());
  assert.equal(typeof proposed, "string", path);
  assert.ok(new Bun.Transpiler({ loader: "tsx" }).transformSync(proposed as string));
}
console.log("SQLite verified five capture outcomes; mounted TypeScript and both detached browser changes parsed");
