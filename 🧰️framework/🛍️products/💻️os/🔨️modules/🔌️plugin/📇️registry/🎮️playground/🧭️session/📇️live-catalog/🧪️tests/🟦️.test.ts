import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {scopedPluginRosterV1,parseScopedPluginRosterV1} from "../🟦️.ts";
import {scopedPluginRosterStreamV1} from "../📡️stream.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("roster publishes only exact session members with canonical metadata",()=>{
 const roster=scopedPluginRosterV1(fixture as never);expect(new Ajv({strict:false}).validate(schema,roster)).toBe(true);expect(roster.plugins).toEqual(fixture.expected);
 const db=new Database(":memory:");try{const rows=db.query("select json_extract(s.value,'$.pluginId') id from json_each(?,'$.session.plugins') s order by id").all(JSON.stringify(fixture)) as {id:string}[];expect(roster.plugins.map(row=>row.pluginId)).toEqual(rows.map(row=>row.id));}finally{db.close();}
 const payload={variant:roster.variant,profile:roster.profile,plugins:roster.plugins},oracle=new Bun.CryptoHasher("sha256").update(JSON.stringify(payload)).digest("hex");expect(roster.revision).toBe(oracle);expect(()=>parseScopedPluginRosterV1({...roster,revision:"0".repeat(64)})).toThrow();
});
test("a superseded or closed stream cannot publish a stale roster",async()=>{
 const roster=scopedPluginRosterV1(fixture as never),waiters:{signal:AbortSignal;resolve:(value:typeof roster)=>void}[]=[],events:unknown[]=[];const stream=scopedPluginRosterStreamV1(signal=>new Promise(resolve=>waiters.push({signal,resolve})),value=>events.push(value));
 stream.refresh();await Promise.resolve();stream.refresh();await Promise.resolve();expect(waiters[0]!.signal.aborted).toBe(true);waiters[0]!.resolve(roster);await Promise.resolve();await Promise.resolve();expect(events).toHaveLength(2);waiters[1]!.resolve(roster);await Promise.resolve();await Promise.resolve();expect(events.at(-1)).toEqual(roster);stream.refresh();await Promise.resolve();stream.close();expect(waiters[2]!.signal.aborted).toBe(true);waiters[2]!.resolve(roster);await Promise.resolve();await Promise.resolve();expect(events.filter(value=>value===roster)).toHaveLength(1);
});
