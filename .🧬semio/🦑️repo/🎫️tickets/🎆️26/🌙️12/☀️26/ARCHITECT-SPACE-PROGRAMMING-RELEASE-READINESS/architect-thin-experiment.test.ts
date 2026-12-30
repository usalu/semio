import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import ts from "typescript";
import fixture from "./architect-thin-selector.json";

const profile = new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/", import.meta.url);

test("the proposed release exception changes only the Architect component selection", () => {
  const definition = JSON.parse(readFileSync(new URL("🧬️schema/🔣️.json", profile), "utf8"));
  const protocol = definition.definitions.PolicyProtocol.const;
  const source = ts.createSourceFile("profile.ts", readFileSync(new URL("🟦️.ts", profile), "utf8"), ts.ScriptTarget.Latest, true);
  const names = new Set(["usesLeanCargoComponentProfileV1", "usesLocalCargoComponentProfileV1", "cargoProfileTargetKeyV1"]);
  const definitions = source.statements.filter(node => ts.isFunctionDeclaration(node) && names.has(node.name?.text ?? ""));
  expect(definitions).toHaveLength(names.size);
  const extracted = ts.transpileModule(definitions.map(node => node.getText(source).replace(/^export /u, "")).join("\n"), {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
  }).outputText;
  const select = Function("protocol", extracted + "\nreturn cargoProfileTargetKeyV1;")(protocol) as (
    request: Readonly<{ mode: string; compositions: readonly string[]; target: string; producer: string; operation: string }>,
    role: string,
    owner: string,
  ) => string;
  const candidate = { package: fixture.package, reason: "Measure the linked browser input against the optimizer bound" };
  const existing = protocol.componentLinks.release.thin as { package: string }[];
  if (!existing.some(row => row.package === candidate.package)) existing.push(candidate);
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT CASE WHEN ?1 = ?2 THEN 'release-wasm' ELSE 'component-lean' END AS selected");
    for (const packageName of [fixture.package, fixture.other]) {
      const expected = oracle.get(packageName, fixture.package) as { selected: string };
      expect(select({ mode: "release", target: fixture.target, compositions: [packageName], producer: "wasm-component", operation: "build" }, "component", "repository")).toBe(expected.selected);
    }
    expect(protocol.settings["release-wasm"].lto).toBe("thin");
  } finally { db.close(); }
});
