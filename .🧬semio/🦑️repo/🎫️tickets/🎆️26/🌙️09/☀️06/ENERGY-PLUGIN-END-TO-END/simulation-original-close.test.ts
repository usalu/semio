import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/original-close.json";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/original-close.schema.json";

test("the cleanup slot follows its retained job across owner exchange", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  db.exec("create table owners (slot integer primary key, operation integer unique, retired integer not null default 0)");
  fixture.reservationOrder.forEach((operation, slot) => db.run("insert into owners (slot, operation) values (?, ?)", [slot, operation]));
  const retire = db.query("update owners set retired=1 where slot=? and operation=? and retired=0");
  expect(retire.run(0, fixture.swapOrder[0]!).changes).toBe(0);
  for (const owner of fixture.swapOrder) {
    const row = db.query<{ slot: number }, [number]>("select slot from owners where operation=?").get(owner);
    expect(retire.run(row!.slot, owner).changes).toBe(1);
    expect(retire.run(row!.slot, owner).changes).toBe(0);
  }
  expect(db.query("select operation from owners where retired=1 order by operation").values().flat()).toEqual(fixture.recoverOrder);
});
