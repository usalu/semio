import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";
import {wardenSourceInventoryV1,wardenSourceDigestV1} from "../🟦️.ts";

test("closed bounded inventory agrees with Ajv and independent SQLite",()=>{
 const validate=new Ajv().compile(schema.$defs.Inventory),db=new Database(":memory:"),sql=db.query(`SELECT count(*) BETWEEN 3 AND 128 AND count(*)=count(DISTINCT value) AND sum(value='🟦️.ts')=1 AND sum(value='../⌨️main/🟦️.ts')=1 AND sum(value='../🧬️schema/🔣️.json')=1 AND sum(value GLOB '/*' OR value GLOB '*[?#%]*' OR instr(value,char(92))>0 OR length(value)>256 OR length(value)=0)=0 AS valid FROM json_each(?1)`);
 for(const row of cases){const doc={definitions:{Sources:{const:row.paths}}},oracle=sql.get(JSON.stringify(row.paths)) as {valid:number};expect(validate(row.paths),row.name).toBe(row.valid);expect(Boolean(oracle.valid),row.name).toBe(row.valid);if(row.valid)expect(wardenSourceInventoryV1(doc),row.name).toEqual(row.paths);else expect(()=>wardenSourceInventoryV1(doc),row.name).toThrow();}
 expect(()=>wardenSourceInventoryV1({definitions:{Sources:{const:null}}})).toThrow();db.close();
});

test("the live inventory is reread and matches the old ordered digest until it expands",()=>{
 const root=mkdtempSync(join(tmpdir(),"warden-inventory-")),loop=join(root,"loop"),main=join(root,"⌨️main"),schemas=join(root,"🧬️schema"),sample=join(root,"📡️sample"),file=join(schemas,"🔣️.json"),paths=cases[0]!.paths;
 try{for(const dir of[loop,main,schemas,sample])mkdirSync(dir);writeFileSync(join(loop,"🟦️.ts"),"loop");writeFileSync(join(main,"🟦️.ts"),"main");writeFileSync(join(sample,"🟦️.ts"),"sample");
  const write=(list:readonly string[])=>writeFileSync(file,JSON.stringify({definitions:{Sources:{const:list}}}));write(paths);
  const old=createHash("sha256").update("loop").update("main").update(readFileSync(file)).digest("hex").slice(0,16);
  expect(wardenSourceDigestV1(file,loop,root)).toBe(old);
  const expanded=cases[1]!.paths;write(expanded);const changed=wardenSourceDigestV1(file,loop,root);expect(changed).not.toBe(old);
  write([...paths,"../../outside"]);expect(()=>wardenSourceDigestV1(file,loop,root)).toThrow();writeFileSync(file,"{");expect(()=>wardenSourceDigestV1(file,loop,root)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
