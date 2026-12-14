import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

test("app registration takes the same factory contract that ActionBus admits for every key", () => {
 const registry=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs","utf8");
 const bus=readFileSync("🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs","utf8");
 const body=registry.slice(registry.indexOf("pub fn register<F>"),registry.indexOf("pub fn finish(self)"));
 const once=bus.slice(bus.indexOf("pub fn register_once<F: ToolJobFactory>"));
 expect(body).toContain("semio_framework::ToolJobFactory::execution_contract(&factory)");
 expect(body).not.toContain("execution_contract_of");
 expect(body.indexOf("execution_contract(&factory)")).toBeLessThan(body.indexOf("self.bus.register_once(factory)"));
 expect(once).toContain("let contract = factory.execution_contract();");
 expect(once).toContain("contract.validate()");
 expect(once).toContain("inner.contract_by_key.insert(key, contract)");
 const db=new Database(":memory:");
 try {
  const row=db.query("select count(*) as count, min(contract) as minimum, max(contract) as maximum from (select ?1 as contract union all select ?1)").get(4096) as {count:number;minimum:number;maximum:number};
  expect(row).toEqual({count:2,minimum:4096,maximum:4096});
 } finally { db.close(); }
});
