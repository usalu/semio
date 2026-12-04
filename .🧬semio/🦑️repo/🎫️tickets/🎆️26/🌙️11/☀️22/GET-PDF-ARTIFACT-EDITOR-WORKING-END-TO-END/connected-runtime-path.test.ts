import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {posix,win32} from "node:path";
import Ajv from "ajv";
import fixture from "./connected-runtime-path.json" with {type:"json"};
import {connectedRuntimePaths} from "./connected-runtime-path.ts";
import instance from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🧬️schema/🔣️.json" with {type:"json"};

test("connected runtime reserves exact cross-platform natural and bridge path headroom",()=>{
 const db=new Database(":memory:"),policy=instance.definitions.DataPolicy.const;
 const valid=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["name","platform","root","accepted"],properties:{name:{type:"string"},platform:{enum:["posix","win32"]},root:{type:"string"},accepted:{type:"boolean"}}});
 try{for(const row of fixture.cases){expect(valid(row),row.name).toBe(true);const path=row.platform==="win32"?win32:posix,data=path.join(row.root,"d"),natural=data+policy.documentSuffix,bridge=path.join(row.root,"a","sessions",".4294967295.ffffffff-ffff-ffff-ffff-ffffffffffff.tmp");const query=db.query<{fits:number},[number,number,number,number,number]>("select (?1<=?5 and ?2<=?5 and ?3<=?5 and ?4<=?5) fits");const oracle=query.get(natural.length,Buffer.byteLength(natural),bridge.length,Buffer.byteLength(bridge),policy.maximumPathLength)!.fits===1&&path.isAbsolute(row.root);expect(oracle,row.name).toBe(row.accepted);if(row.accepted)expect(connectedRuntimePaths(row.root,path),row.name).toEqual({data,bridge:path.join(row.root,"a"),vite:path.join(row.root,"v")});else expect(()=>connectedRuntimePaths(row.root,path),row.name).toThrow();}}finally{db.close();}
});
