import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {publishClosedSnapshotManifestV1} from "../../📜️manifest/💾️closed-publication/🟦️.ts";
import {snapshotRecordCaptureEntriesV1,withSnapshotScratchEntriesV1,type SnapshotCaptureEntriesV1} from "../🔌️capture.ts";
import fixture from "./🔣️.json" with {type:"json"};

async function exercise(entries:SnapshotCaptureEntriesV1,output:string){
 entries.transaction(()=>{
  for(const [path,fingerprint,digest,written] of fixture.entries)entries.set(path!,[fingerprint!,digest??null],written??undefined);
 });
 expect(entries.size).toBe(4);
 expect([...entries.unknownHashPaths()].sort()).toEqual(fixture.unknown);
 expect(entries.writtenMtime("z/cache")).toBe("11");
 expect(entries.get("__proto__")).toBeUndefined();
 expect(entries.has("a/replaced")).toBe(true);
 entries.setHash("a/cache","observed");
 const [path,fingerprint,hash]=fixture.replaced;
 entries.set(path!,[fingerprint!,hash!]);
 expect(entries.writtenMtime(path!)).toBeUndefined();
 entries.forget("ä/cache");
 expect([...entries.digestRows()]).toEqual(fixture.expected);
 await publishClosedSnapshotManifestV1(output,entries.publicationRows());
 const closed=JSON.parse(readFileSync(output,"utf8"));
 expect(closed).toEqual({version:1,open:false,entries:Object.fromEntries(fixture.expected.map(([name,print,digest])=>[name,[print,digest]]))});
}

test("capture entries preserve the physical manifest and recovered write times",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-capture-entries-"));
 try{
  await exercise(snapshotRecordCaptureEntriesV1(Object.create(null)),join(root,"record.json"));
  await withSnapshotScratchEntriesV1(root,async fresh=>{
   const disk=await fresh();
   await exercise(disk,join(root,"disk.json"));
   expect((await fresh()).size).toBe(0);
  });
  expect(readdirSync(root).sort()).toEqual(["disk.json","record.json"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("capture scratch pages can be retired while traversing and clean up on refusal",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-capture-entries-"));
 try{
  await expect(withSnapshotScratchEntriesV1(root,async fresh=>{
   const disk=await fresh();
   const count=300;
   disk.transaction(()=>{for(let i=0;i<count;i++)disk.set(i.toString().padStart(3,"0"),["print",null]);});
   const observed:string[]=[];
   for(const path of disk.paths()){
    observed.push(path);
    disk.forget(path);
   }
   expect(observed).toEqual(Array.from({length:count},(_,i)=>i.toString().padStart(3,"0")));
   expect(disk.size).toBe(0);
   throw Error("capture refused");
  })).rejects.toThrow("capture refused");
  expect(readdirSync(root)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
