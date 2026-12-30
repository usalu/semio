import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { killedUnitsV1 } from "../🟦️.ts";
import cases from "./unit-signals.json" with { type: "json" };

test("unit signal evidence identifies an unexplained termination without changing retry classification", () => {
  using db = new Database(":memory:");
  const oracle = db.query("SELECT json_extract(?1, ?2) AS signal, json_extract(?1, ?3) AS transient");
  for (const row of cases) {
    const [result] = killedUnitsV1([{ pass: "release", package: "actor-input", crate: "actor_input", crateTypes: ["lib"], exit: row.exit, peakRssBytes: 186302464 }], "linux");
    expect(result, row.name).toBeDefined();
    expect({ signal: result!.name, transient: Number(result!.transient) }, row.name).toEqual(oracle.get(JSON.stringify(row), "$.signal", "$.transient"));
    expect(result!.text, row.name).toContain(row.english);
    if (row.german !== null) expect(result!.text, row.name).toContain(row.german);
    if (row.signal === "SIGTERM") expect(result!.text).not.toContain("crashed");
  }
});
