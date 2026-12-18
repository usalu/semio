import {expect,test} from "bun:test";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1} from "../../🟦️.ts";
import {landBindDependenciesV1,landBindNestedDependenciesV1,landDependenciesCurrentV1,landDependencyHashV1,landDependencyStampV1} from "../🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-stamp-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const world=(directory:string)=>{
 const root=join(directory,"live"),overlay=join(directory,"lane"),generation=join(directory,"generation-1");
 put(join(root,"pkg/index.ts"),"a");put(join(root,"app/index.ts"),"b");put(join(overlay,"app/index.ts"),"b");
 mkdirSync(join(generation,"node_modules/@scope"),{recursive:true});put(join(generation,"node_modules/external/index.js"),"e");
 symlinkSync(join(root,"pkg"),join(generation,"node_modules/@scope/pkg"),"junction");
 symlinkSync(join(generation,"node_modules"),join(root,"node_modules"),"junction");
 symlinkSync(join(generation,"node_modules"),join(root,"app/node_modules"),"junction");
 mkdirSync(overlay,{recursive:true});
 return {root,overlay,generation,folders:["","app","pkg"]};
};
const bind=(w:ReturnType<typeof world>,trace=new Map<string,boolean>())=>{
 const limits=readLandPolicyV1();
 landBindDependenciesV1(w.root,w.overlay,limits,"",trace);landBindNestedDependenciesV1(w.root,w.overlay,limits,w.folders,trace);
 return landDependencyStampV1(w.root,w.overlay,w.folders,trace);
};

test("a binding records what its links resolved to, and its stamp stays current until a fact it read moves",scratch(directory=>{
 const w=world(directory),trace=new Map<string,boolean>(),stamp=bind(w,trace);
 expect([...trace]).toEqual([["pkg",false]]);
 expect(stamp.offsets).toEqual(["pkg"]);
 expect(readlinkSync(join(w.overlay,"node_modules/@scope/pkg"))).toBe(join(w.root,"pkg"));
 expect(landDependenciesCurrentV1(w.root,w.overlay,w.folders,JSON.parse(JSON.stringify(stamp)))).toBe(true);
}));

test("every fact the binding read invalidates the stamp when it moves: a new generation, a lane without its dependencies, a workspace folder the lane gained, a folder with links of its own",scratch(directory=>{
 const w=world(directory),stamp=bind(w),current=()=>landDependenciesCurrentV1(w.root,w.overlay,w.folders,stamp);
 expect(current()).toBe(true);
 put(join(w.overlay,"pkg/index.ts"),"a");
 expect(current(),"the lane gained the workspace folder a link resolves to").toBe(false);
 rmSync(join(w.overlay,"pkg"),{recursive:true});
 expect(current()).toBe(true);
 rmSync(join(w.overlay,"app/node_modules"),{recursive:true,force:true});
 expect(current(),"a lane folder lost its dependencies").toBe(false);
 landBindNestedDependenciesV1(w.root,w.overlay,readLandPolicyV1(),w.folders);
 const next=join(directory,"generation-2");
 mkdirSync(join(next,"node_modules"),{recursive:true});put(join(next,"node_modules/other/index.js"),"o");
 rmSync(join(w.root,"node_modules"));symlinkSync(join(next,"node_modules"),join(w.root,"node_modules"),"junction");
 expect(landDependenciesCurrentV1(w.root,w.overlay,w.folders,stamp),"the live dependencies are another generation").toBe(false);
 const rebound=bind(w);
 expect(landDependenciesCurrentV1(w.root,w.overlay,w.folders,rebound)).toBe(true);
 put(join(w.root,"pkg/node_modules/x"),"x");
 expect(landDependenciesCurrentV1(w.root,w.overlay,w.folders,rebound),"a workspace folder gained dependencies of its own").toBe(false);
}));

test("a stamp that is torn, foreign, of another version or for other folders is never current",scratch(directory=>{
 const w=world(directory),stamp=bind(w);
 for(const value of [undefined,null,"x",{},{version:2,offsets:[],hash:stamp.hash},{...stamp,hash:"0".repeat(64)},{...stamp,offsets:[1]},{...stamp,offsets:"pkg"}])expect(landDependenciesCurrentV1(w.root,w.overlay,w.folders,value),JSON.stringify(value)).toBe(false);
 expect(landDependenciesCurrentV1(w.root,w.overlay,[...w.folders,"extra"],stamp)).toBe(false);
 expect(landDependencyHashV1(w.root,w.overlay,w.folders,stamp.offsets)).toBe(stamp.hash);
 expect(existsSync(join(w.overlay,"node_modules"))&&!lstatSync(join(w.overlay,"node_modules")).isSymbolicLink()).toBe(true);
}));
