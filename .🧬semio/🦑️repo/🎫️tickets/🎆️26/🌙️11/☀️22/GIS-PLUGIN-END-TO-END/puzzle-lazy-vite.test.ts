import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createServer as createHttpServer} from "node:http";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {createServer,type Plugin} from "vite";
const {managedWasmPackagesVitePluginV1}=await import(resolve("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🕸️wasm/📦️delivery/🟦️.ts"));
import fixture from "./puzzle-lazy-vite-fixture.json" with {type:"json"};

test("Vite transforms the cold factory before requesting its managed dynamic module",async()=>{
 const root=mkdtempSync(join(import.meta.dir,"🗑️generated/vite-lazy-")),delivery=join(root,"owned"),entry=join(delivery,fixture.entry),events:string[]=[];mkdirSync(delivery);
 writeFileSync(join(root,"home.js"),'import { registrations } from "/factory.js"; export const ready=registrations.length;');writeFileSync(join(root,"gis.js"),'import { registrations } from "/factory.js"; export const ready=registrations.length;');writeFileSync(join(root,"factory.js"),`export const registrations=[{plugin:"puzzle",create:()=>import(${JSON.stringify(fixture.package)})}];`);
 let attempts=0,flight:Promise<string>|undefined,fail=false;const marker="export const ready='proven';";
 async function produce(){if(!flight){attempts++;const reject=fail;flight=new Promise<string>((ok,no)=>setTimeout(()=>reject?no(Error("fixture admission refused")):ok(marker),20));}const active=flight;try{return await active;}finally{if(flight===active)flight=undefined;}}
 const lazy:Plugin={name:"fixture-owned-lazy",enforce:"pre",async load(id){if(id.split("?")[0]!==entry)return;events.push("load");return produce();}};
 const managed=managedWasmPackagesVitePluginV1([{packageName:fixture.package,root:delivery,entry,files:[fixture.entry,fixture.wasm],entrypoint:"generated"}]) as Plugin;
 const vite=await createServer({configFile:false,root,logLevel:"silent",plugins:[managed,lazy],optimizeDeps:{entries:[join(root,"home.js"),join(root,"gis.js")],exclude:[fixture.package]},server:{middlewareMode:true,watch:null,fs:{strict:false}}}),http=createHttpServer(vite.middlewares),sql=new Database(":memory:");
 try{
  await new Promise<void>((ok,no)=>{http.once("error",no);http.listen(0,"127.0.0.1",ok);});const address=http.address();if(!address||typeof address==="string")throw Error("loopback port required");const base=`http://127.0.0.1:${address.port}`;
  expect((await fetch(base+"/home.js")).status).toBe(200);expect((await fetch(base+"/gis.js")).status).toBe(200);const factory=await fetch(base+"/factory.js");expect(factory.status).toBe(200);const transformed=await factory.text();expect(transformed).toContain("/owned/engine.js");expect(attempts).toBe(0);
  const match=transformed.match(/import\(["']([^"']+)["']\)/u);if(!match)throw Error("Vite dynamic import path required: "+transformed);const url=match[1]!;
  fail=true;const denied=await fetch(base+url);expect(denied.status).not.toBe(200);expect(attempts).toBe(1);fail=false;
  const responses=await Promise.all([fetch(base+url),fetch(base+url)]);expect(responses.map(r=>r.status)).toEqual([200,200]);expect((await responses[0]!.text())).toContain("proven");expect(attempts).toBe(2);
  expect((sql.query("select json_extract(?, '$.cases[2].attempts') n").get(JSON.stringify(fixture)) as {n:number}).n).toBe(attempts);
  expect(await Promise.all([produce(),produce()])).toEqual([marker,marker]);expect(attempts).toBe(3);
 }finally{sql.close();await vite.close();await new Promise<void>(ok=>http.close(()=>ok()));rmSync(root,{recursive:true,force:true});}
},30000);
