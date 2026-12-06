import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./surface-import.json";

test("Nx task arguments imports the actual owner failure surface",async()=>{
 const source=readFileSync(new URL("../🟨️.mjs",import.meta.url),"utf8"),db=new Database(":memory:");
 try{const row=db.query("select instr(?1, ?2)>0 as present").get(source,`from "${fixture.dependency}"`) as {present:number};expect(row.present).toBe(1);const surface=await import(new URL("../🧯️surface/🟨️.mjs",import.meta.url).href);for(const name of fixture.exports)expect(typeof surface[name as keyof typeof surface]).toBe("function");const args=await import(new URL("../🟨️.mjs",import.meta.url).href);expect(typeof args.executeLiteralBuildArgumentsV1).toBe("function");}finally{db.close();}
});
