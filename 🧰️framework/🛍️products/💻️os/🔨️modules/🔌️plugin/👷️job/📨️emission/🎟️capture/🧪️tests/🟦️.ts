import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import law from "./🔣️.json";
test("original emitted metadata remains one owner while its caller loan follows custody",()=>{
 const db=new Database(":memory:");db.exec("CREATE TABLE source(owner TEXT, value TEXT); CREATE TABLE caller(phase TEXT, loans INTEGER)");
 const original="v".repeat(law.wideTextBytes);db.query("INSERT INTO source VALUES ('producer',?)").run(original);
 for(const owner of ["capture","mounted"]){db.transaction(()=>{db.query("UPDATE source SET owner=?").run(owner);db.query("INSERT INTO caller VALUES (?,1)").run(owner)})();const row=db.query("SELECT count(*) AS owners, length(value) AS bytes, value FROM source").get() as {owners:number,bytes:number,value:string};expect(row.owners).toBe(1);expect(row.bytes).toBe(law.wideTextBytes);expect(row.value).toBe(original);}
 expect(db.query("SELECT min(loans) AS loans FROM caller").get()).toEqual({loans:1});db.exec("DELETE FROM source; DELETE FROM caller");expect(db.query("SELECT count(*) AS owners FROM source").get()).toEqual({owners:0});db.close();
});

test("the admission receipt preserves canonical identity and is visible only after settlement", () => {
  const db = new Database(":memory:");
  try {
    db.exec(`CREATE TABLE receipt (
      operation_id TEXT, generation TEXT, invocation_id TEXT,
      mutations INTEGER, inverse_mutations INTEGER, settled INTEGER NOT NULL
    )`);
    const receipt = law.receipt;
    db.query("INSERT INTO receipt VALUES (?, ?, ?, ?, ?, 0)").run(
      receipt.operationId, receipt.generation, receipt.invocationId,
      receipt.mutations, receipt.inverseMutations,
    );
    const held = db.query("SELECT rowid, invocation_id FROM receipt").get();
    const published = db.query(`SELECT rowid, operation_id, generation, invocation_id,
      mutations, inverse_mutations FROM receipt WHERE settled = 1`);
    expect(published.get()).toBeNull();
    db.exec("UPDATE receipt SET settled = 1");
    const maximum = ((1n << 64n) - 1n).toString();
    expect(published.all()).toEqual([{
      ...held as { rowid: number },
      operation_id: maximum,
      generation: maximum,
      invocation_id: `operation:${maximum}:${maximum}`,
      mutations: 0,
      inverse_mutations: 0,
    }]);
  } finally {
    db.close();
  }
});
test("owned emitted lanes move as one source without changing their values",()=>{
 const db=new Database(":memory:");db.exec("CREATE TABLE accepted(owner TEXT PRIMARY KEY, operations TEXT, metadata TEXT)");
 const operations=JSON.stringify(law.ownedProducer.mutationValues),metadata="v".repeat(law.wideTextBytes);
 db.query("INSERT INTO accepted VALUES ('producer',?,?)").run(operations,metadata);
 const before=db.query("SELECT operations,metadata FROM accepted WHERE owner='producer'").get();
 db.transaction(()=>{db.query("UPDATE accepted SET owner='source' WHERE owner='producer'").run()})();
 expect(db.query("SELECT operations,metadata FROM accepted WHERE owner='source'").get()).toEqual(before);
 expect(db.query("SELECT count(*) AS owners FROM accepted").get()).toEqual({owners:1});
 db.exec("DELETE FROM accepted");expect(db.query("SELECT count(*) AS owners FROM accepted").get()).toEqual({owners:0});db.close();
});

test("mounted handoff keeps the capture retirement bound to its original decoder", () => {
  const db = new Database(":memory:");
  db.exec("CREATE TABLE capture (decoder TEXT PRIMARY KEY); INSERT INTO capture VALUES ('original')");
  db.exec("CREATE TABLE mounted (input TEXT PRIMARY KEY); INSERT INTO mounted VALUES ('emission')");
  const retire = db.query("DELETE FROM capture WHERE decoder = ?");
  const pendingAfterHandoff = db.query("SELECT decoder FROM capture").get() !== null;
  const foreignDecoderAccepted = retire.run("foreign").changes > 0;
  retire.run("original");
  const terminalAfterOwnerClose = db.query("SELECT decoder FROM capture").get() === null;
  expect({ foreignDecoderAccepted, pendingAfterHandoff, terminalAfterOwnerClose }).toEqual(law.mountedHeader.captureRetirement);
  expect(db.query("SELECT input FROM mounted").get()).toEqual({ input: "emission" });
  db.close();
});

test("mounted retirement leaves unrelated eager capacity with its owner", () => {
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE capacity (owner TEXT PRIMARY KEY, bytes INTEGER NOT NULL)");
    const eager = law.mountedHeader.unrelatedEagerBytes;
    const insert = db.query("INSERT INTO capacity VALUES (?, ?)");
    insert.run("other", eager);
    insert.run("mounted", 8);
    expect(db.query("DELETE FROM capacity WHERE owner = ? RETURNING bytes").get("mounted")).toEqual({ bytes: 8 });
    expect(db.query("SELECT bytes FROM capacity WHERE owner = ?").get("other")).toEqual({ bytes: eager });
  } finally {
    db.close();
  }
});
