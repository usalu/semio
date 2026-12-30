import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {rustDependencyKindV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🧭️ownership/🟦️.ts";
import cases from "./rust-dependency-kind-cases.json";
test("manifest dependency evidence is conservative",()=>{const db=new Database(":memory:");try{for(const r of cases){const x=db.query("select case when ?1 then 'production' when ?2 then 'unknown' when ?3 then 'dev-only' else 'unknown' end as kind").get(r.normal,r.unknown,r.dev) as {kind:string};expect(x.kind,r.id).toBe(r.result);expect(rustDependencyKindV1(r.toml,r.query),r.id).toBe(r.result)}}finally{db.close()}});
