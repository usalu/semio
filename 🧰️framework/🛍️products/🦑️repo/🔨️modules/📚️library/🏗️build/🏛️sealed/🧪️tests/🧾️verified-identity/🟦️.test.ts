import{afterEach,expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{chmodSync,lstatSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{candidateKeepsEveryFileV1}from"../../📤️promotion/🟦️.ts";
import{partitionGroupV1,partitionUsableV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{readSealedSnapshotV1,readSealedVerifiedV1,sealedEntryOfV1,sealedFileIdentityV1,sealedHashV1,sealedSnapshotTrustedV1,trustSealedSnapshotV1,verifySealedSnapshotV1,writeSealedFileV1,type SealedPointerV1,type SealedTreeV1}from"../../🟦️.ts";
import vectors from"./vectors.json"with{type:"json"};

const roots:string[]=[];
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
const world=(text='{"version":1,"files":[{"label":"a"}]}')=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"verified-"));roots.push(root);
 const entry=sealedEntryOfV1(root,"door"),digest=sealedHashV1(text),pointer:SealedPointerV1={version:1,entry:"door",digest,loader:"b".repeat(64),bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};
 writeSealedFileV1(entry.snapshot(digest),text,0o444);
 return{root,entry,digest,pointer,text,path:entry.snapshot(digest)};
};
const rewrite=(path:string,text:string)=>{chmodSync(path,0o644);writeFileSync(path,text);chmodSync(path,0o444);};

test.each(vectors.identity)("the identity of a stored file is its device, inode, size and both times: $identity",row=>{
 expect(sealedFileIdentityV1({dev:BigInt(row.row.dev),ino:BigInt(row.row.ino),size:BigInt(row.row.size),mtimeNs:BigInt(row.row.mtimeNs),ctimeNs:BigInt(row.row.ctimeNs)})).toBe(row.identity);
});

test("a stored snapshot is hashed once: the first read records its identity, the next reads trust it",()=>{
 const{entry,digest,pointer,text,path}=world();
 expect(readSealedVerifiedV1(entry)).toEqual({});
 expect(readSealedSnapshotV1(entry,pointer)).toBe(text);
 const identity=sealedFileIdentityV1(lstatSync(path,{bigint:true}));
 expect(readSealedVerifiedV1(entry)).toEqual({[digest]:identity});
 expect(sealedSnapshotTrustedV1(entry,digest,identity)).toBe(true);
 expect(verifySealedSnapshotV1(entry,pointer)).toBe(true);
 expect(readSealedSnapshotV1(entry,pointer)).toBe(text);
});

test("bytes that change under the same name lose their trust and are hashed again",()=>{
 const{entry,pointer,text,path}=world();
 expect(verifySealedSnapshotV1(entry,pointer)).toBe(true);
 const damaged=text.replace('"a"','"b"');expect(damaged.length).toBe(text.length);
 rewrite(path,damaged);
 expect(readSealedSnapshotV1(entry,pointer),"the identity moved with the write").toBeUndefined();
 expect(verifySealedSnapshotV1(entry,pointer)).toBe(false);
 rewrite(path,text);
 expect(readSealedSnapshotV1(entry,pointer),"the restored bytes hash to the name again and are trusted under the new identity").toBe(text);
 expect(verifySealedSnapshotV1(entry,pointer)).toBe(true);
});

test("a snapshot of another size is refused whatever the record says",()=>{
 const{entry,digest,pointer,text,path}=world();
 expect(readSealedSnapshotV1(entry,pointer)).toBe(text);
 rewrite(path,text+" ");
 trustSealedSnapshotV1(entry,digest,sealedFileIdentityV1(lstatSync(path,{bigint:true})));
 expect(readSealedSnapshotV1(entry,pointer)).toBeUndefined();
 expect(verifySealedSnapshotV1(entry,pointer)).toBe(false);
});

test("trust is by identity, not by content: a record names the file it was made for",()=>{
 const{entry,digest,pointer,text,path}=world(),damaged=text.replace('"a"','"b"');
 rewrite(path,damaged);
 trustSealedSnapshotV1(entry,digest,sealedFileIdentityV1(lstatSync(path,{bigint:true})));
 expect(verifySealedSnapshotV1(entry,pointer),"negative control: a record that was made for these exact bytes is believed").toBe(true);
 writeFileSync(join(entry.directory,"verified.json"),JSON.stringify({[digest]:"1:2:3:4:5"}));
 expect(verifySealedSnapshotV1(entry,pointer),"a record of another identity is ignored and the hash refuses the damaged bytes").toBe(false);
});

test("a torn or foreign record is no record",()=>{
 const{entry,digest,pointer,text}=world();
 for(const body of["{","[]","null",JSON.stringify({[digest]:7}),JSON.stringify({"not a digest":"1:2:3:4:5"})]){
  writeFileSync(join(entry.directory,"verified.json"),body);
  expect(readSealedVerifiedV1(entry),body).toEqual({});
  expect(readSealedSnapshotV1(entry,pointer),body).toBe(text);
 }
});

test("the record keeps only the newest identities",()=>{
 const{entry,digest}=world();
 for(let index=0;index<20;index++)trustSealedSnapshotV1(entry,sealedHashV1("d"+index),String(index));
 trustSealedSnapshotV1(entry,digest,"x");
 const record=readSealedVerifiedV1(entry);
 expect(Object.keys(record).length).toBeLessThanOrEqual(8);
 expect(record[digest]).toBe("x");
 expect(record[sealedHashV1("d19")]).toBe("19");
 expect(record[sealedHashV1("d0")]).toBeUndefined();
});

test("the digest of a snapshot equals the one a third-party hash computes",()=>{
 const{digest,text,path}=world('{"version":1,"files":[{"label":"ü ✓"}]}');
 const python=Bun.spawnSync(["python3","-I","-c","import hashlib,sys;sys.stdout.write(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())",path]);
 expect(python.stdout.toString()).toBe(digest);
 expect(sealedHashV1(readFileSync(path,"utf8"))).toBe(digest);
 expect(text.length).toBeGreaterThan(0);
});

test("a group is usable and leaves a verified record of every snapshot it checked",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"verified-group-"));roots.push(root);
 const make=(name:string)=>{const entry=sealedEntryOfV1(root,name),text=JSON.stringify({version:1,entry:name,files:[]}),digest=sealedHashV1(text),loader="loader",loaderHash=sealedHashV1(loader);
  const tree:SealedTreeV1={files:[["shared","a".repeat(64),"s"]],directories:[],listings:[],absent:[]};
  writeSealedFileV1(entry.snapshot(digest),text,0o444);writeSealedFileV1(entry.loader(loaderHash),loader);
  writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:2,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:0,syntaxMilliseconds:0,loadMilliseconds:0},tree}));
  return{version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};};
 const group=partitionGroupV1(make("door"),[make("one"),make("two")]);
 expect(partitionUsableV1(root,group)).toBe(true);
 for(const pointer of[group.door,...group.kernels])expect(readSealedVerifiedV1(sealedEntryOfV1(root,pointer.entry))[pointer.digest]).toBeDefined();
 expect(partitionUsableV1(root,group)).toBe(true);
});

const tree=(rows:readonly(readonly[string,string])[]|null):SealedTreeV1|null=>rows===null?null:{files:rows.map(([path,sha])=>[path,sha,"s"] as const),directories:[],listings:[],absent:[]};
test.each(vectors.keeps)("a candidate keeps every file of the snapshot it replaces: $name",row=>{
 expect(candidateKeepsEveryFileV1(tree(row.previous as never),tree(row.tree as never))).toBe(row.keeps);
 using database=new Database(":memory:");
 database.exec("CREATE TABLE previous(path TEXT); CREATE TABLE candidate(path TEXT)");
 for(const[path]of(row.previous??[]))database.query("INSERT INTO previous VALUES(?)").run(path);
 for(const[path]of(row.tree??[]))database.query("INSERT INTO candidate VALUES(?)").run(path);
 const removed=database.query<{count:number},[]>("SELECT COUNT(*) AS count FROM (SELECT path FROM previous EXCEPT SELECT path FROM candidate)").get()!.count;
 expect(row.previous!==null&&row.tree!==null&&removed===0).toBe(row.keeps);
});
