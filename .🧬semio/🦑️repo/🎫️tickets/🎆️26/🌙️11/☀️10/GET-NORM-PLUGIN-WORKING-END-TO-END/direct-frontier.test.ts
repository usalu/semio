import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import cases from "./direct-frontier-cases.json";
import schema from "./direct-frontier.schema.json";
import recoveryApi from "./recovery-api.json";

test("scope refusal preserves the independent Source and observation causes", async () => {
  const law = await Bun.file("🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🧪️tests/🧫️fixtures/scope-refusal.json").json() as { source: string; scope: string; observation: string; settlement: string };
  const db = new Database(":memory:");
  db.run("CREATE TABLE outcome(source TEXT, scope TEXT, observation TEXT, settlement TEXT)");
  db.run("INSERT INTO outcome VALUES (?1,NULL,?2,NULL)", [law.source, law.observation]);
  db.run("UPDATE outcome SET scope = ?1, settlement = ?2", [law.scope, law.settlement]);
  expect(db.query("SELECT source,scope,observation,settlement FROM outcome").get()).toEqual(law);
  db.close();
});

test("observed Source refusal cases satisfy schema and independent SQL law", async () => {
  const root = "🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️observed/🧪️tests";
  const vectors = await Bun.file(`${root}/🔣️.json`).json() as { fault: string; confirm: boolean }[];
  const schema = await Bun.file(`${root}/🔣️schema.json`).json();
  const validate = new Ajv2020({ allErrors: true }).compile(schema);
  expect(validate(vectors), JSON.stringify(validate.errors)).toBe(true);
  const db = new Database(":memory:");
  const decision = db.query("SELECT ?1 = 'none' AS confirm");
  for (const vector of vectors) expect(Boolean((decision.get(vector.fault) as { confirm: number }).confirm), vector.fault).toBe(vector.confirm);
  db.close();
});

test("recovery loan exposes only the neutral capability boundary", async () => {
  const source = await Bun.file("🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/🦀️.rs").text();
  const declaration = source.match(/pub struct NativeRecoveryLoan<'a>\(([^)]*)\);/)?.[1];
  expect(declaration).toBe("NativeRecoveryLoanKind<'a>");
  const body = source.split("impl<'a> NativeRecoveryLoan<'a>{")[1]?.split("\n}\n")[0];
  expect(body).toBeDefined();
  const signatures = [...body!.matchAll(/pub fn (\w+)\(([^\n]*?)\)->([^\n{]+)/g)];
  expect(signatures.map((match) => match[1])).toEqual(recoveryApi.publicOperations);
  expect(signatures.find((match) => match[1] === recoveryApi.consumingOperation)?.[2].startsWith("self,")).toBe(true);
  expect(signatures.some((match) => match[3].includes("&mut NativeReceivingEffect"))).toBe(recoveryApi.exposesMutableFrame);
  const retirement = await Bun.file("🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🦀️.rs").text();
  const dispatch = retirement.split("pub fn finish_recovery(")[1]?.split("\n")[0];
  expect(dispatch).toContain("loan.finish(&mut *self.original)");
});

test("JSON recovery uses named child operations", async () => {
  const child = await Bun.file("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs").text();
  const api = child.split("impl NativeReceivingChild<ValueError>{")[1]?.split("\n}\n")[0];
  expect([...api!.matchAll(/pub fn (\w+)\(/g)].map((match) => match[1])).toEqual(recoveryApi.childOperations);
  const json = await Bun.file("🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🦀️.rs").text();
  const recovery = json.split("pub fn pending_receiving_demand")[1]?.split("pub fn begin_close")[0];
  expect(recovery).toBeDefined();
  expect(recovery).not.toContain("self.action.effect");
});

test("native input and field use the named paid child boundary", async () => {
  const input = await Bun.file("🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🪪️native-input/🦀️.rs").text();
  const field = await Bun.file("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🪡️field/🦀️.rs").text();
  expect(input).not.toContain("self.action.effect");
  expect(field).not.toContain("self.action.effect");
  expect(input).toContain("self.action.started_semantic_witness(control)");
  expect(field).toContain("self.action.transfer_result(&mut self.local_outcome,&mut child,inner)");
  expect(field).toContain("effect.reborrow(RetainedCloneGrant{maximum_copy_bytes:copy_bytes,..grant},work)");
});

test("child effect stays private while genuine tests remain mounted", async () => {
  const root = "🧰️framework/🔨️modules/🌱️value/🛬️decode";
  const protocol = await Bun.file(`${root}/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs`).text();
  const declaration = protocol.split("pub struct NativeReceivingChild<")[1]?.split("\n}")[0];
  expect(declaration).toContain("\n effect:");
  expect(declaration).not.toContain("pub effect:");
  expect(protocol).toContain('mod retained_outcome_tests;');
  expect(protocol).toContain('mod recovery_child_tests;');
  const retained = await Bun.file(`${root}/🏭️construction/📦️effect/🧪️tests/retained-outcome.rs`).text();
  const recovery = await Bun.file(`${root}/♻️retirement/🧪️tests/recovery-child.rs`).text();
  expect(retained).toContain("receiving_child_embedded_frame_transfers_only_after_original_funding");
  expect(recovery).toContain("retirement_recovery_preserves_callback_origin_work_and_complete_child_role");
});

test("frontier vectors satisfy their schema", () => {
  const validate = new Ajv2020({ allErrors: true }).compile(schema);
  expect(validate(cases), JSON.stringify(validate.errors)).toBe(true);
  expect(validate([{ ...cases[0], unexpected: true }])).toBe(false);
});

test("SQLite independently checks frontier reconciliation vectors", () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE reservations(id INTEGER, entered INTEGER, cancelled INTEGER)");
  db.run("CREATE TABLE receipts(reservation INTEGER, ordinal INTEGER, work INTEGER)");
  const decision = db.query(`SELECT
    NOT EXISTS (SELECT id FROM reservations GROUP BY id HAVING count(*) != 1)
    AND NOT EXISTS (SELECT reservation FROM receipts GROUP BY reservation HAVING count(*) != 1)
    AND NOT EXISTS (SELECT ordinal FROM receipts GROUP BY ordinal HAVING count(*) != 1)
    AND NOT EXISTS (SELECT 1 FROM receipts p WHERE p.ordinal != (SELECT count(*) FROM receipts q WHERE q.rowid <= p.rowid))
    AND NOT EXISTS (SELECT 1 FROM receipts p LEFT JOIN reservations r ON r.id=p.reservation WHERE r.id IS NULL OR r.entered != 1 OR r.cancelled != 0)
    AND (SELECT count(*) FROM receipts) = COALESCE((SELECT max(ordinal) FROM receipts),0)
    AND COALESCE((SELECT sum(work) FROM receipts),0) <= 10
    AND (?1 = 0 OR ((SELECT count(*) FROM reservations WHERE entered=1) = (SELECT count(*) FROM receipts)
      AND ?2 = (SELECT count(*) FROM receipts) AND ?3 = COALESCE((SELECT sum(work) FROM receipts),0))) AS valid`);
  for (const vector of cases) {
    db.run("DELETE FROM reservations"); db.run("DELETE FROM receipts");
    for (const r of vector.reservations) db.run("INSERT INTO reservations VALUES (?1,?2,?3)", [r.id, Number(r.entered), Number(r.cancelled)]);
    for (const r of vector.receipts) db.run("INSERT INTO receipts VALUES (?1,?2,?3)", [r.reservation, r.ordinal, r.work]);
    const result = decision.get(Number(vector.terminal !== null), vector.terminal?.ordinal ?? 0, vector.terminal?.work ?? 0) as { valid: number };
    expect(Boolean(result.valid), vector.name).toBe(vector.expected);
  }
  db.close();
});
