/** 🧪️ A landing is held while it is written, its deletions travel with its files, and a change that cannot be a group still lands.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {conflictedV1} from "../../../../../🤝️shared-worktree/🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {groupEventsV1,openGroupsV1} from "../../../../../🤝️shared-worktree/🧩️change-group/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landGroupedApplyV1} from "../🟦️.ts";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"land-group-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const hash=(text:string):string=>createHash("sha256").update(text).digest("hex");
const seeded=():string=>{const root=temp();mkdirSync(join(root,"a"),{recursive:true});writeFileSync(join(root,"a","old.ts"),"old\n");writeFileSync(join(root,"a","gone.ts"),"gone\n");return root;};
const changeset=(extra:readonly string[]=[]):LandChangesetV1=>{
 const writes=["a/old.ts","a/new.ts",...extra];
 return {stage:{version:1,id:"t",lane:"agent",title:"t",bases:{},deletes:["a/gone.ts"]},entries:[...writes.map(path=>({path,op:"write",area:"a",base:null,after:hash("after\n")})),{path:"a/gone.ts",op:"delete",area:"a",base:hash("gone\n"),after:null}],bytes:new Map(writes.map(path=>[path,new TextEncoder().encode("after\n")]))} as unknown as LandChangesetV1;
};

test("every file is held while the landing writes, deletions happen after the release",()=>{
 const root=seeded(),seen:[string,boolean,boolean][]=[],said:string[]=[];
 landGroupedApplyV1(root,changeset(),{lockRoot:temp(),before:step=>seen.push([step.phase,conflictedV1(root,"a/old.ts"),existsSync(join(root,"a","gone.ts"))])},"test","en",line=>said.push(line),readLandPolicyV1());
 expect(seen.filter(row=>row[0]!=="delete").map(row=>row[1])).toEqual(seen.filter(row=>row[0]!=="delete").map(()=>true));
 expect(seen.filter(row=>row[0]==="delete")).toEqual([["delete",false,true]]);
 expect([readFileSync(join(root,"a","new.ts"),"utf8"),existsSync(join(root,"a","gone.ts")),openGroupsV1(groupEventsV1(root)),said]).toEqual(["after\n",false,[],[]]);
});

test("a failed landing releases its holds",()=>{
 const root=seeded();
 expect(()=>landGroupedApplyV1(root,changeset(),{lockRoot:temp(),rename:()=>{throw new Error("no");}},"test","en",()=>{},readLandPolicyV1())).toThrow();
 expect([openGroupsV1(groupEventsV1(root)),conflictedV1(root,"a/old.ts"),readFileSync(join(root,"a","old.ts"),"utf8")]).toEqual([[],false,"old\n"]);
});

test("a change too large for one set still lands and says why in the asked language",()=>{
 const root=seeded(),said:string[]=[],many=Array.from({length:260},(_,index)=>`a/f${index}.ts`);
 landGroupedApplyV1(root,changeset(many),{lockRoot:temp()},"test","de",line=>said.push(line),readLandPolicyV1());
 expect([existsSync(join(root,"a","f259.ts")),said.length,said[0]!.includes("höchstens 256")]).toEqual([true,1,true]);
});
