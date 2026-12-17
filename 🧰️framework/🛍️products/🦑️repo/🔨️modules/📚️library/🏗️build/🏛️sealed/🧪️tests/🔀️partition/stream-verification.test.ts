import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{sealedEntryOfV1,verifySealedSnapshotV1,type SealedPointerV1}from"../../🟦️.ts";
import fixture from"./🔣️stream-verification.json" with{type:"json"};

test("bounded verification checks exact bytes, utf8 and physical identity",()=>{
 const root=mkdtempSync(join(tmpdir(),"seal-")),entry=sealedEntryOfV1(root,"entry"),db=new Database(":memory:");
 try{
  mkdirSync(entry.directory,{recursive:true});
  for(const row of fixture.cases){const bytes=Buffer.from("a".repeat(row.prefixBytes)+row.tail),digest=new Bun.CryptoHasher("sha256").update(bytes).digest("hex"),pointer={digest,bytes:bytes.length} as SealedPointerV1;writeFileSync(entry.snapshot(digest),bytes);const oracle=db.query("select ?1 = ?2").get(bytes.length,pointer.bytes) as Record<string,number>;expect(Boolean(Object.values(oracle)[0])).toBe(row.valid);expect(verifySealedSnapshotV1(entry,pointer)).toBe(row.valid);expect(verifySealedSnapshotV1(entry,{...pointer,bytes:pointer.bytes+1})).toBe(false);if(bytes.length){writeFileSync(entry.snapshot(digest),Buffer.alloc(bytes.length,0x62));expect(verifySealedSnapshotV1(entry,pointer)).toBe(false);}}
  const invalid=Buffer.from([0xff]),digest=new Bun.CryptoHasher("sha256").update(invalid).digest("hex"),pointer={digest,bytes:invalid.length} as SealedPointerV1;writeFileSync(entry.snapshot(digest),invalid);expect(verifySealedSnapshotV1(entry,pointer)).toBe(false);rmSync(entry.snapshot(digest));expect(verifySealedSnapshotV1(entry,pointer)).toBe(false);
  if(process.platform!=="win32"){const target=join(root,"target");writeFileSync(target,"x");const linkDigest=new Bun.CryptoHasher("sha256").update("x").digest("hex");symlinkSync(target,entry.snapshot(linkDigest));expect(verifySealedSnapshotV1(entry,{digest:linkDigest,bytes:1} as SealedPointerV1)).toBe(false);}
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
