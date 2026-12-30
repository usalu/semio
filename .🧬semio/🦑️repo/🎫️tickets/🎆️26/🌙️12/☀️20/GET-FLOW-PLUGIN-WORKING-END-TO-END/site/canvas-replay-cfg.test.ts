import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./canvas-replay-cfg.json" with {type:"json"};
test("Vello replay stays outside the WASIP2 scene build", async()=>{
 const valid=new Ajv().compile({type:"array",items:{type:"object",required:["arch","env","replay"],properties:{arch:{type:"string"},env:{type:"string"},replay:{type:"boolean"}},additionalProperties:false}});
 expect(valid(cases)).toBe(true);
 const db=new Database(":memory:");
 for(const row of cases) expect(Boolean(db.query("select not (?1 = 'wasm32' and ?2 = 'p2')").values(row.arch,row.env)[0]![0])).toBe(row.replay);
 db.close();
 const p="🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🖌️renderer/📦️shape-and-command/🦀️.rs";
 const source=await Bun.file(p).text();
 for(const name of ["replay_into","replay_into_with"]) expect(source).toContain('#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]\n    pub(super) fn '+name+'(');
});
