import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/🎟️source/🪪️staged-origin.json";
test("same Source issuer law",()=>{const db=new Database(":memory:");try{const query=db.query("select ?1 in ('same','next') as accepted");for(const row of fixture.cases)expect(Boolean((query.get(row.source) as {accepted:number}).accepted),row.name).toBe(row.accepted);}finally{db.close();}});
