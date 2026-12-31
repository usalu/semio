import {expect,mock,test} from "bun:test";
import {Database} from "bun:sqlite";

test("browser-site dispatch prints one receipt and the actual candidate path",async()=>{
 const base=new URL("../../🟦️.ts",import.meta.url),site=new URL("./🌐️browser-site/🏗️run/🟦️.ts",base),metadataSite=new URL("./🌐️browser-site/🟦️.ts",base),result={version:1,owner:"os-dev:local-site-candidate:remodel:react",variant:"remodel",path:"/neutral/site",receiptSha256:"b".repeat(64),nativeCores:[{pluginId:"neutral",file:"core",path:"/neutral/core",bytes:1,sha256:"a".repeat(64)}]},segments=["browser-site","remodel","release"];
 let calls=0,metadataCalls=0;const received:unknown[][]=[];mock.module(site.href,()=>({runNativeBrowserSiteV1:async(...args:unknown[])=>{calls++;received.push(args);return result;}}));mock.module(metadataSite.href,()=>({runNativeBrowserSiteV1:async()=>{metadataCalls++;}}));
 const {DevScript}=await import(base.href),obj=Object.create(DevScript.prototype);Object.defineProperties(obj,{invocation:{value:{capabilities:{arguments:["repo","dev",...segments]}},writable:true},implementationRoot:{value:"/owner"},repoRoot:{value:"/workspace"}});
 const lines:string[]=[],previous=console.log;console.log=(...values:unknown[])=>{lines.push(values.join(" "));};
 try{await obj.run(segments);expect(calls).toBe(1);expect(received[0]).toEqual(["/owner","/workspace",obj.invocation]);const db=new Database(":memory:");db.run("create table lines(value text)");for(const line of lines)db.run("insert into lines values (?)",[line]);const rows=db.query("select value from lines where json_valid(value)").all() as {value:string}[];expect(rows).toHaveLength(1);expect(JSON.parse(rows[0]!.value)).toEqual(result);expect((db.query("select count(*) n from lines where value=?").get("Local site remodel: /neutral/site") as {n:number}).n).toBe(1);db.close();
 obj.invocation={capabilities:{arguments:["repo","dev","browser-site","other","release"]}};await expect(obj.run(segments)).rejects.toThrow("Exact native site command required");expect(calls).toBe(1);
 const metadata=[...segments,"--dependency-metadata=workspace"];obj.invocation={capabilities:{arguments:["repo","dev",...metadata]}};const count=lines.length;await obj.run(metadata);expect(metadataCalls).toBe(1);expect(calls).toBe(1);expect(lines).toHaveLength(count);
 }finally{console.log=previous;}
});
