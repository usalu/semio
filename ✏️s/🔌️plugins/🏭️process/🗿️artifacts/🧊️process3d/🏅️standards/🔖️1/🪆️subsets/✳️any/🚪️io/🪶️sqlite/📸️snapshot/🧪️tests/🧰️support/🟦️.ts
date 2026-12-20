/** 🏭️ Authored complete Process3d fixture and independent SQLite input factory. */
import { Database } from "bun:sqlite";
import type { Process3dSnapshot, Process3dWorkingSolid, Process3dMeasureRecipe, StockQuantity } from "../../../../../🧬️schema/📸️snapshot/🟦️.ts";
import { process3dSnapshotToSqliteDatabase } from "../../🟦️.ts";
import corpus from "../🧫️fixtures/🔣️.json";
import cohort from "../🧫️fixtures/🚦️public/🔣️.json";
import sql from "../../🗄️.sql" with { type: "text" };
import { processSqliteLayout } from "../../schema-layout";
import { sqliteSnapshotMetadataSql as metadata } from "@semio-tech/framework/io/sqlite-snapshot/schema";

/** 🧫️ Creates the actual Source owner without a native carrier or inferred model. */
export function process3dSqliteFixture(hex: string): Process3dSnapshot {
  const f = { bits: BigInt("0x" + hex) };
  const pose = { position: [f, f, f] as [typeof f, typeof f, typeof f], axis: [f, f, f] as [typeof f, typeof f, typeof f], angle: f };
  const literal = corpus.literal;
  const recipes: Process3dMeasureRecipe[] = [{ recipe: "discCut", diameter: literal, kerf: "", orientation: { kind: "axial" } }, { recipe: "bladeCut", kerf: "", length: literal, depth: "" }, { recipe: "pocketCut", diameter: literal, depth: "" }, { recipe: "boreDrill", radius: "", depth: literal }, { recipe: "cylinderAttach", radius: literal, length: "" }, { recipe: "boxAttach", width: "", depth: literal, height: "" }];
  const solids: Process3dWorkingSolid[] = [{ kind: "box", width: f, depth: f, height: f }, { kind: "cylinder", radius: f, height: f }, { kind: "frustum", bottomRadius: f, topRadius: f, height: f }, { kind: "sphere", radius: f }, { kind: "importedMesh", meshUrl: literal }, { kind: "importedSolid", brepPack: literal }, { kind: "reference", referenceId: literal }];
  const child = (n: number) => { const c = corpus.childAddresses[n]!; return { childId: c.childId, target: { artifactId: c.artifactId, dialect: { artifactKind: c.artifactKind, standard: c.standard, subset: c.subset } } }; };
  return {
    workshop: { machines: [{ id: "", label: { en: literal, de: "" }, description: { en: "", de: literal }, iconId: "", catalogId: "", capabilities: recipes.map(recipe => ({ id: "", label: { en: literal, de: "" }, description: { en: "", de: literal }, iconId: "", recipe, duration: { setupSeconds: f, secondsPerCubicMeter: f }, parameters: [{ id: literal, label: { en: "", de: literal }, value: f, unit: "length" as const, min: f, max: f, step: f }], rules: (corpus.stockQuantities as StockQuantity[]).flatMap(quantity => [{ id: "", left: { operand: "stock" as const, quantity }, comparison: "atLeast" as const, right: { operand: "parameter" as const, id: literal }, factor: f, margin: f, severity: "error" as const, message: { en: literal, de: "" } }, { id: "", left: { operand: "placement" as const, quantity: "edgeDistance" as const }, comparison: "atMost" as const, right: { operand: "constant" as const, value: f }, factor: f, margin: f, severity: "warning" as const, message: { en: "", de: literal } }]) })) }, { id: "", label: { en: "", de: "" }, description: { en: "", de: "" }, iconId: literal, capabilities: [] }] },
    stockId: corpus.rootStock.id, stockLabel: corpus.rootStock.label, stockPose: pose,
    stockPayload: { id: corpus.payloadStock.id, label: corpus.payloadStock.label, solid: solids[0]!, pose },
    stockSolid: child(0), steps: child(1),
    stepPayloads: [...solids.flatMap(solid => [{ id: "", label: literal, input: "stock", enabled: false, origin: { machineId: "", capabilityId: literal }, measure: { measure: "cut" as const, tool: solid, pose } }, { id: "", label: literal, input: "stock", enabled: true, measure: { measure: "attach" as const, component: solid, pose } }]), { id: literal, label: "", input: "stock", enabled: true, measure: { measure: "drill", radius: f, depth: f, pose } }],
    toolSolids: [child(0), child(0)],
  };
}

/** 🪶️ Builds genuine SQLite bytes with independent BunSQLite from explicit domain rows. */
export async function independentProcess3dSqliteFile(hex: string, encoding: "binary" | "text", edited = false): Promise<Uint8Array> {
  const domain = await process3dSnapshotToSqliteDatabase(process3dSqliteFixture(hex));
  const database = new Database(":memory:", { safeIntegers: true });
  try {
    database.exec(sql + metadata);
    for (const table of domain.tables) {
      const width = processSqliteLayout(sql).find(entry => entry.name === table.name)!.width;
      const insert = database.query("INSERT INTO " + table.name + " VALUES(" + Array(width).fill("?").join(",") + ")");
      for (const row of table.rows) insert.run(...row.values);
    }
    database.query("INSERT INTO semio_snapshot VALUES(1,?,?,?,1,?)").run(cohort.dialect.artifactKind, cohort.dialect.standard, cohort.dialect.subset, encoding);
    database.exec("PRAGMA application_id=" + cohort.applicationId + ";PRAGMA user_version=" + cohort.userVersion);
    if (edited) database.query("UPDATE " + cohort.independentEdit.table + " SET " + cohort.independentEdit.column + "=?").run(cohort.independentEdit.value);
    if ((database.query("PRAGMA integrity_check").get() as { integrity_check: string }).integrity_check !== "ok" || database.query("PRAGMA foreign_key_check").all().length) throw Error("Independent Process3d SQLite integrity");
    return database.serialize();
  } finally { database.close(); }
}
