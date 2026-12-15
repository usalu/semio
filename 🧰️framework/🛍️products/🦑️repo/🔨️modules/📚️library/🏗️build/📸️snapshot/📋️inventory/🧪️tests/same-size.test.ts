/** 🧪️ A same-size in-place edit with a new mtime is a content change: the capture must copy it, and the lane must hold the new bytes.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {lstat,mkdir,mkdtemp,readFile,rm,utimes,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotCaptureV1} from "../../🟦️.ts";
import {type SnapshotPolicyV1} from "../../🪨️lane-store/🟦️.ts";

const worker=process.env.SEMIO_TEST_SNAPSHOT_WORKER,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR,variable=schema.definitions.Protocol.const.environment;
const limits={...policy,roots:fixture.roots,rustRoots:fixture.rustRoots,rootInputs:fixture.rootInputs,excludedSegments:fixture.excludedSegments} as SnapshotPolicyV1;

test("capture copies same-size in-place edits, with the mtime moved forward or kept to the second",async()=>{
 if(!worker||!artifacts)throw Error("SEMIO_TEST_SNAPSHOT_WORKER and SEMIO_TEST_ARTIFACT_DIR are required; this test never skips silently");
 const parent=await mkdtemp(join(artifacts,"snapshot-same-size-")),root=join(parent,"root"),base=join(parent,"snap"),before=process.env[variable];
 process.env[variable]=worker;
 try{
  for(const name of fixture.files){if(process.platform==="win32"&&name.includes("\n"))continue;await mkdir(dirname(join(root,name)),{recursive:true});await writeFile(join(root,name),name);}
  const path=join(root,"src/nested/data"),lane=join(base,"fixture","src/nested/data"),request={root,lane:"fixture"},ports={base,heavyMembers:fixture.heavyMembers,link:async()=>{},sleep:async()=>{}};
  await writeFile(path,"alpha\nbeta\ngamma\n");
  const first=await snapshotCaptureV1(request,ports,limits),warm=await snapshotCaptureV1(request,ports,limits);
  expect(warm.copied).toBe(0);expect(warm.digest).toBe(first.digest);
  const size=(await lstat(path)).size,inode=(await lstat(path,{bigint:true})).ino;
  let last=first.digest;
  for(const [content,keepSecond] of [["alpha\ngamma\nbeta\n",false],["gamma\nbeta\nalpha\n",true]] as const){
   const stamp=(await lstat(path)).mtime;
   await writeFile(path,content);
   if(keepSecond)await utimes(path,stamp,new Date(Math.floor(stamp.getTime()/1000)*1000+999));
   expect((await lstat(path)).size).toBe(size);expect((await lstat(path,{bigint:true})).ino).toBe(inode);
   const edited=await snapshotCaptureV1(request,ports,limits);
   expect(edited.consistent).toBe(true);expect(edited.copied).toBe(1);expect(edited.digest).not.toBe(last);
   expect(await readFile(lane,"utf8")).toBe(content);
   last=edited.digest;
  }
 }finally{if(before===undefined)delete process.env[variable];else process.env[variable]=before;await rm(parent,{recursive:true,force:true});}
});
