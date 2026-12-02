import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { runtimeComponentClosure } from "@semio-tech/repo-lib/inventory/tooling";
import { preparedComponentVerdict } from "../../../♻️activation/🟦️.ts";
import { componentSourceVerdictV1 } from "../../../../🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./🔌️recovery.json", import.meta.url), "utf8")) as {
  components: { pluginId: string; dependsOn?: string[] }[];
  cases: { name: string; facts: { pluginId: string; directoryPresent: boolean; descriptorPluginId?: string; bridgePresent: boolean; artifactMarkerPresent: boolean; receipt: boolean; sources: "missing" | "current" }[]; verdicts: string[]; build: string[] }[];
};

test.each(fixture.cases)("lazy recovery: $name", (row) => {
  const closure = runtimeComponentClosure(fixture.components, [{ id: "gis", appScoped: true }]);
  const verdicts = row.facts.map((facts) => preparedComponentVerdict({ ...facts, sourceVerdict: facts.sources === "missing" ? componentSourceVerdictV1(facts.receipt ? "receipt" : undefined, "missing", () => null) : { kind: "current" } }, {}).kind);
  expect(verdicts).toEqual(row.verdicts);
  const build = closure.filter((id) => verdicts[row.facts.findIndex((facts) => facts.pluginId === id)] !== "prepared");
  expect(build).toEqual(row.build);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE components (id TEXT, directory INTEGER, descriptor TEXT, bridge INTEGER, marker INTEGER, receipt INTEGER, sources TEXT)");
    const insert = db.prepare("INSERT INTO components VALUES (?, ?, ?, ?, ?, ?, ?)");
    for (const facts of row.facts) insert.run(facts.pluginId, +facts.directoryPresent, facts.descriptorPluginId ?? null, +facts.bridgePresent, +facts.artifactMarkerPresent, +facts.receipt, facts.sources);
    const oracle = db.query("SELECT id FROM components WHERE NOT (directory AND descriptor = id AND bridge AND marker AND receipt AND sources = 'current') ORDER BY id").all() as { id: string }[];
    expect(oracle.map(({ id }) => id)).toEqual(row.build);
  } finally { db.close(); }
});
