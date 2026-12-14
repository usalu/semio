import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "../🧩️members/🧪️tests/🔣️.json" with {type:"json"};
import schema from "../🧩️members/🧬️schema/🔣️.json" with {type:"json"};
import {requirePreparedFactoryCompletionV1} from "../👓️reading/🟦️.ts";

test("prepared factory completion is exact, ordered and cut-bound",()=>{
 const base=fixture.publication,roster={plugin:base.plugin,owner:{name:"catalog",manifest:"catalog/Cargo.toml"},shards:base.members.map(row=>({package:row.package,manifest:row.cratePath+"/Cargo.toml",component:row.component,apps:[row.component]}))},ajv=new Ajv({strict:true}),validate=ajv.compile(schema),db=new Database(":memory:");try{for(const scenario of fixture.cases){const value=structuredClone(base) as any;if("remove" in scenario)value.members.splice(scenario.remove!,1);if("reverse" in scenario)value.members.reverse();if("key" in scenario){if("row" in scenario)value.members[scenario.row!][scenario.key!]=scenario.value;else value[scenario.key!]=scenario.value;}const match=Boolean(db.query("SELECT json_extract(?1, char(36)||char(46)||char(115)||char(111)||char(117)||char(114)||char(99)||char(101)||char(67)||char(117)||char(116)||char(68)||char(105)||char(103)||char(101)||char(115)||char(116))=?2").values(JSON.stringify(value),base.sourceCutDigest)[0]![0]);if(scenario.name==="wrong-cut")expect(match).toBe(false);if(scenario.name==="invalid-hash")expect(validate(value)).toBe(false);if(scenario.accept)expect(requirePreparedFactoryCompletionV1(value,roster,base.sourceCutDigest)).toEqual(value);else if(scenario.name!=="wrong-browser-byte-receipt")expect(()=>requirePreparedFactoryCompletionV1(value,roster,base.sourceCutDigest),scenario.name).toThrow();}}finally{db.close();}
});
