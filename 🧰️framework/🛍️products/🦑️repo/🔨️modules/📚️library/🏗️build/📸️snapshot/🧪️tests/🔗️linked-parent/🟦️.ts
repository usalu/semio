/** 🔗️ Contract: a link inside a lane never carries a write, a rename or a delete into the live tree.
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {snapshotCaptureV1,snapshotCopyConvergedV1,snapshotCopyFileV1,snapshotOwnPathV1,snapshotRemoveFileV1} from "../../🟦️.ts";
import {readLandPolicyV1} from "../../../🚉️land/🟦️.ts";
import fixture from "./🔣️.json";

const linked=fixture.linked;
const world=()=>{
 const home=mkdtempSync(join(tmpdir(),"linked-parent-")),root=join(home,"live"),base=join(home,"s");
 const put=(path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
 for(const [path,text] of Object.entries(fixture.live))put(path,text);
 const held=Object.keys(fixture.live).filter(path=>path.startsWith(linked+"/"));
 const facts=()=>held.map(path=>[statSync(join(root,path)).ino,readFileSync(join(root,path),"utf8")]);
 const link=()=>{const lane=join(base,"lane");mkdirSync(lane,{recursive:true});rmSync(join(lane,linked),{recursive:true,force:true});symlinkSync(join(root,linked),join(lane,linked),"junction");return lane;};
 return {home,root,base,put,held,facts,link};
};

test("no lane mutation follows a link standing in the way",()=>{
 const {home,root,held,facts,link}=world();
 try{
  const before=facts();
  for(const mutate of [(lane:string,path:string)=>snapshotRemoveFileV1(lane,path),(lane:string,path:string)=>snapshotCopyFileV1(root,lane,path,3),(lane:string,path:string)=>snapshotCopyConvergedV1(root,lane,path,3)])for(const path of held){
   const lane=link();mutate(lane,path);
   expect(facts()).toEqual(before);
   expect(lstatSync(join(lane,linked),{throwIfNoEntry:false})?.isSymbolicLink()??false).toBe(false);
  }
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("live files survive every cut of a lane that holds a link, byte for byte with the same inodes",async()=>{
 const {home,root,base,put,facts,link}=world();
 try{
  const before=facts();
  for(const step of fixture.steps){
   put("Cargo.toml",`[workspace]\nmembers=${JSON.stringify(step.members)}\n`);
   link();
   await snapshotCaptureV1({root,lane:"lane"},{base,heavyMembers:[],sleep:async()=>{}});
   expect(facts(),step.name).toEqual(before);
  }
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("a path outside the lane is refused and no source root is ever linked",()=>{
 for(const path of fixture.refused)expect(()=>snapshotOwnPathV1(tmpdir(),path),path).toThrow();
 const policy=readLandPolicyV1();
 expect(policy.overlay.links).not.toContain(linked);
});
