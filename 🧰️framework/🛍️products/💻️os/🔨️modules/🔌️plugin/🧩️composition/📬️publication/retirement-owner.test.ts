import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import fixture from "./retirement-owner.json";

test("receiving recovery borrows the original retirement loan",()=>{
 const db=new Database(":memory:");
 for(const path of fixture.sources){
  const source=readFileSync(path,"utf8"),pattern=new RegExp(`([a-z0-9_]+)::${fixture.type}`,"g"),owners=[...source.matchAll(pattern)].map(row=>row[1]);
  expect(owners.length).toBeGreaterThan(0);
  for(const owner of owners)expect((db.query("select ? = ? as correct").get(owner,fixture.owner) as {correct:number}).correct).toBe(1);
 }
 const manifest=readFileSync(new URL("./📦️packages/🦀️rust/Cargo.toml",import.meta.url),"utf8");
 expect(manifest).toContain(`${fixture.manifest} =`);db.close();
});
