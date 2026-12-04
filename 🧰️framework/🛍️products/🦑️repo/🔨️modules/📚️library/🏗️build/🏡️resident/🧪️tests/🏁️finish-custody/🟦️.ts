import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

test("learning or termination failure cannot strand a completed slice or its queued peer",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);const db=new Database(":memory:"),oracle=db.query("SELECT 1 AS accepted");
 for(const row of fixture){const child=Bun.spawn([process.execPath,fileURLToPath(new URL("./👷️fixture.ts",import.meta.url)),row.fault],{stdout:"pipe",stderr:"pipe"}),out=await new Response(child.stdout).text(),err=await new Response(child.stderr).text(),code=await child.exited;expect(code,err).toBe(0);const result=JSON.parse(out);expect(Boolean((oracle.get() as {accepted:number}).accepted)).toBe(row.expected);expect(result.outcome,row.fault).toBe(row.expected);expect(result.starts).toBe(2);expect(result.releases).toBe(result.bookings);if(row.fault==="learn")expect(result.writes).toBeGreaterThan(0);}
 db.close();
},10000);
