import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const file=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts");

test("planned reads remain in the capture lifetime and reject a moved binding",async()=>{
 const source=await readFile(file,"utf8"),start=source.indexOf("const planned=()=>tracked(async()=>{");
 expect(start).toBeGreaterThan(-1);
 const end=source.indexOf("\n    });",start);expect(end).toBeGreaterThan(start);
 const declaration=source.slice(start,end+"\n    });".length);
 let live=true,calls=0,move=false;const events:string[]=[];
 const tracked=async(fn:()=>Promise<unknown>)=>{if(!live)throw Error("closed");return fn();};
 const custody={recheck:async()=>{events.push("ownership");}},context={recheck:async()=>{events.push("store");}},root="/candidate",control={},ownership={};
 const current=async()=>{events.push("current");return {sha256:move&&++calls===2?"changed":"same"};};
 const inputs=async()=>{events.push("inputs");return {plans:[]};};
 const build=new Function("tracked","custody","context","root","control","ownership","readJavascriptDependencyCurrentBindingsV1","inspectJavascriptDependencyInputPlansReadV1","concurrentEditV1",declaration+";return planned;");
 const planned=build(tracked,custody,context,root,control,ownership,current,inputs,()=>Error("moved"));
 expect(await planned()).toEqual({current:{sha256:"same"},inputs:{plans:[]}});
 expect(events).toEqual(["ownership","current","inputs","current","ownership","store"]);
 calls=0;move=true;await expect(planned()).rejects.toThrow("moved");
 live=false;await expect(planned()).rejects.toThrow("closed");
});

test("ownership facade closes with the native capture",async()=>{
 const source=await readFile(file,"utf8"),line=source.split("\n").find(x=>x.includes("const heldOwnership:BunWorkspaceInstallationCustodyV1="));
 expect(line).toBeDefined();
 const declaration=line!.trim().replace(":BunWorkspaceInstallationCustodyV1", "");
 const create=new Function("custody","tracked","state",`let live=true;${declaration};return {heldOwnership,close:()=>{live=false;state.live=false}};`);
 const custody={scopes:[{manifest:"package.json",packages:[]}],observed:()=>({root:"/candidate",texts:[]}),recheck:async()=>{}},state={live:true};
 const tracked=async(fn:()=>Promise<unknown>)=>{if(!state.live)throw Error("closed");return fn();};
 const {heldOwnership,close}=create(custody,tracked,state);
 expect(heldOwnership.observed().root).toBe("/candidate");await heldOwnership.recheck();close();
 expect(()=>heldOwnership.observed()).toThrow("Live dependency capture");await expect(heldOwnership.recheck()).rejects.toThrow("closed");
});
