import {expect,test} from "bun:test";
import Ajv from "ajv";
import picomatch from "picomatch";
import schema from "../../👁️watch/🧬️schema/🔣️.json";
import readySchema from "../../👁️watch/🧬️schema/🚦️ready/🔣️.json";
import cases from "./👁️watch-events.json";

test("neutral watch cases match the schema and independent path matching",()=>{
 const validate=new Ajv({strict:true}).compile(schema),files=["space.space.pack","space.space.spr",...(["artifacts/node-a","config/node-a","artifacts/node-b","config/node-b"].flatMap(ref=>["pack","spr"].map(ext=>`artifacts/${ref}.${ext}`)))];
 for(const row of cases){expect(validate(row.event)).toBe(true);const affected=row.event.overflow||row.event.paths.some(entry=>files.some(file=>entry.path===file||entry.directory&&picomatch(`${entry.path}/**`)(file)));expect(affected).toBe(row.affected);}
});

test("the watch stream begins with a closed ready frame",()=>{
 const ready=new Ajv({strict:true}).compile(readySchema);
 expect(ready({version:1,ready:true})).toBe(true);
 expect(ready({version:1,ready:false})).toBe(false);
 expect(ready({version:1,ready:true,extra:true})).toBe(false);
});
