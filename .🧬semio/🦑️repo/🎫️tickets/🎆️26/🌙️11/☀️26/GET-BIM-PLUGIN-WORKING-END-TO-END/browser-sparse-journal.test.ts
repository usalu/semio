import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import fixture from "./browser-sparse-journal-fixture.json" with {type:"json"};
const workspace=process.cwd(),moduleRoot="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot";
test("door selected nested import advances despite an empty journal",async()=>{
 const {snapshotDoorRequestV1}=await import(resolve(workspace,moduleRoot,"🚪️door/🟦️.ts")),{snapshotAcquireV1}=await import(resolve(workspace,moduleRoot,"⏩️advance/🟦️.ts"));
 const generated=resolve(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});const scratch=mkdtempSync(join(generated,"sparse-")),root=join(scratch,"live"),base=join(scratch,"base"),store=join(scratch,"store"),put=(path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text)};mkdirSync(store,{recursive:true});
 try{put(fixture.test,'import {ready} from "../producer/owner.ts"; void ready;\n');put(fixture.producer,fixture.initial);const opts={base,store,heavyMembers:[],link:async()=>{},sleep:async()=>{},journal:(_s:string,cursor:any)=>({cursor:cursor??{},events:[]})};
 const first=await snapshotAcquireV1({root,lane:"one",mode:"root",base,build:true},opts);expect(first?.via).toBe("listing");put(fixture.producer,fixture.changed);put(fixture.dependency,fixture.contents);
 const named=snapshotDoorRequestV1(root,["repo","test-file","--json","--",fixture.test],["test-file",fixture.test],{},"root","entry",root);expect(named.extraPaths).toContain(fixture.dependency);expect(named.extraPaths).toContain(fixture.producer);
 const second=await snapshotAcquireV1({root,lane:"one",mode:"root",base,build:true},{...opts,extraPaths:named.extraPaths,extraDirectories:named.extraDirectories});expect(second?.via).toBe("journal");expect(second?.consistent).toBe(true);expect(readFileSync(join(second!.snapshotRoot,fixture.dependency),"utf8")).toBe(fixture.contents);expect(readFileSync(join(second!.snapshotRoot,fixture.producer),"utf8")).toBe(fixture.changed);const db=new Database(":memory:");try{const result=db.query("select ?1 = ?2 and ?3 = ?4 as equal").get(readFileSync(join(second!.snapshotRoot,fixture.dependency),"utf8"),fixture.contents,readFileSync(join(second!.snapshotRoot,fixture.producer),"utf8"),fixture.changed) as {equal:number};expect(result.equal).toBe(1)}finally{db.close()}
 }finally{rmSync(scratch,{recursive:true,force:true})}
});
