import {test,expect} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync} from "node:fs";
import {join} from "node:path";
import {landBindDependenciesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";

test("reused lane retains a removed dependency binding",()=>{
 const generated=join(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"bindings-")),live=join(root,"live"),lane=join(root,"lane"),old=join(root,"old"),current=join(live,"node_modules","current");
 try{mkdirSync(old,{recursive:true});mkdirSync(current,{recursive:true});mkdirSync(join(lane,"node_modules"),{recursive:true});symlinkSync(old,join(lane,"node_modules","removed"),"junction");landBindDependenciesV1(live,lane);expect(existsSync(join(live,"node_modules","removed"))).toBe(false);expect(realpathSync(join(lane,"node_modules","removed"))).toBe(realpathSync(old));expect(realpathSync(join(lane,"node_modules","current"))).toBe(realpathSync(current));}finally{rmSync(root,{recursive:true,force:true});try{rmSync(generated);}catch{}}
});
