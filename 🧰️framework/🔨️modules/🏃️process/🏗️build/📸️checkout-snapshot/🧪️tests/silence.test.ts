/** 🤫️ Contract: a snapshot capture that lands on a mount of its own gives that volume the declared markers once, the system data volume is never written, and an abort is never swallowed. */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {silenceSnapshotVolumeV1} from "../🟦️.ts";

const scratch=()=>realpathSync(mkdtempSync(join(tmpdir(),"snapshot-silence-")));
const markers=[".fseventsd/no_log",".metadata_never_index"];

test("a base folder on a mount of its own gets the markers at the volume root, once",async()=>{
 const volume=scratch(),base=join(volume,"s");mkdirSync(base);
 try{
  await silenceSnapshotVolumeV1(base,new AbortController().signal,{platform:"darwin",mountOf:()=>volume});
  for(const marker of markers)expect(existsSync(join(volume,marker)),marker).toBe(true);
  expect(existsSync(join(base,".fseventsd"))).toBe(false);
 }finally{rmSync(volume,{recursive:true,force:true});}
});

test("the system data volume and other platforms are never written",async()=>{
 const volume=scratch(),base=join(volume,"s");mkdirSync(base);
 try{
  await silenceSnapshotVolumeV1(base,new AbortController().signal,{platform:"darwin",mountOf:()=>"/System/Volumes/Data"});
  const other=join(volume,"o");mkdirSync(other);
  await silenceSnapshotVolumeV1(other,new AbortController().signal,{platform:"linux",mountOf:()=>volume});
  for(const marker of markers)expect(existsSync(join(volume,marker)),marker).toBe(false);
 }finally{rmSync(volume,{recursive:true,force:true});}
});

test("an aborted capture is not swallowed",async()=>{
 const volume=scratch(),base=join(volume,"a");mkdirSync(base);
 try{
  const controller=new AbortController();controller.abort();
  await expect(silenceSnapshotVolumeV1(base,controller.signal,{platform:"darwin",mountOf:()=>volume})).rejects.toBeDefined();
 }finally{rmSync(volume,{recursive:true,force:true});}
});
