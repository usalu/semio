/** 📍️ Tests for the sibling placement of funded child images against an independent oracle: a parent and a hash map to the host-level sibling directory, anything below the parent is refused.
 * @see ../🧬️schema/🔣️.json */
import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{dirname,join,resolve}from"node:path";
import{testPythonV1}from"../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import corpus from"./🔣️.json"with{type:"json"};
import{nativeRecomputableRetirementVerdictV1}from"../../🧹️whole/🟦️.ts";
import{nativeSuccessfulChildJournalV1}from"../../🧹️cleanup/♻️retirement/📋️contract/🟦️.ts";
import{NATIVE_STORAGE_SIBLING_V1,nativeStorageSiblingDirectoryV1,nativeStorageSiblingHashV1,nativeStorageSiblingMountOfV1,requireNativeStorageSiblingV1}from"../🟦️.ts";
const oracle=(...args:string[])=>{const python=testPythonV1();if(python===null)throw Error("Python required by the sibling oracle");const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),...args],{encoding:"utf8"});if(result.status!==0)throw result.error??Error(result.stderr);return JSON.parse(result.stdout.trim());};
const answers=oracle("answers",join(import.meta.dir,"🔣️.json")),slash=(value:string)=>value.replaceAll("\\","/");
const posix=process.platform!=="win32";
test("the corpus is schema-valid",()=>{expect(validateJsonSchemaSubset(schema.definitions.Corpus,corpus,schema)).toEqual([]);expect(NATIVE_STORAGE_SIBLING_V1.separator).toBe("-");expect(NATIVE_STORAGE_SIBLING_V1.hashPattern).toBe("^[a-f0-9]{"+NATIVE_STORAGE_SIBLING_V1.hashMinimumCharacters+","+NATIVE_STORAGE_SIBLING_V1.hashMaximumCharacters+"}$");});
test.skipIf(!posix)("a parent and a hash map to the sibling directory of the oracle and of the hand-checked rows",()=>{
 const ours=corpus.placement.map(row=>nativeStorageSiblingDirectoryV1(row.parent,row.hash));
 expect(ours).toEqual(answers.placement);expect(ours).toEqual(corpus.placement.map(row=>row.directory));
});
test.skipIf(!posix)("the inverse of every placement is its hash",()=>{
 const ours=corpus.placement.map(row=>nativeStorageSiblingHashV1(row.parent,row.directory));
 expect(ours).toEqual(answers.inverse);expect(ours).toEqual(corpus.placement.map(row=>row.hash));
 for(const row of corpus.placement)expect(requireNativeStorageSiblingV1(row.parent,row.directory)).toBe(row.hash);
});
test.skipIf(!posix)("anything below the parent root, the parent itself or a foreign sibling is refused",()=>{
 expect(corpus.refused.map(row=>nativeStorageSiblingHashV1(row.parent,row.directory)??null)).toEqual(answers.refused);
 for(const row of corpus.refused)expect(()=>requireNativeStorageSiblingV1(row.parent,row.directory)).toThrow("sibling");
});
test.skipIf(!posix)("a malformed hash never yields a directory",()=>{
 expect(answers.badHash.every((value:unknown)=>value===null)).toBe(true);
 for(const row of corpus.badHash)expect(()=>nativeStorageSiblingDirectoryV1(row.parent,row.hash)).toThrow("hash");
});
test("the sibling never lies below the parent directory and never equals it",()=>{
 const parent=join(process.platform==="win32"?"C:\\":"/","w","store","b","n"),directory=nativeStorageSiblingDirectoryV1(parent,"a".repeat(40));
 expect(slash(directory).startsWith(slash(parent)+"/")).toBe(false);expect(directory).not.toBe(parent);expect(nativeStorageSiblingHashV1(parent,directory)).toBe("a".repeat(40));
});

const GiB=1073741824,line=(value:unknown)=>JSON.stringify(value)+"\n",bytes=(text:string)=>new TextEncoder().encode(text);
const childRow=(id:string,directory:string)=>({id,owner:"repository:nx-namespace",kind:"compiler-state",bytes:167903232,phase:"reserved",child:{version:1,allocation:id,parentIdentity:"[\"linux\",1,2,1610612736,\"mapping\"]",directory,filesystemBytes:166723584,maximumPhysicalBytes:167772160,policySha256:"a".repeat(64)}});
test("reclaim retires a sibling before its parent: the parent journal keeps the funded charge until the sibling is retired",()=>{
 const id="b".repeat(32),directory=nativeStorageSiblingDirectoryV1("/w/store/b/n","c".repeat(40)),held=line({type:"reserved",allocation:childRow(id,directory)})+line({type:"committed",id});
 expect(()=>nativeSuccessfulChildJournalV1(bytes(held),GiB)).toThrow("child custody remains held");
 expect(()=>nativeSuccessfulChildJournalV1(bytes(held+line({type:"retiring",id})+line({type:"retired",id})),GiB)).not.toThrow();
 expect(nativeRecomputableRetirementVerdictV1([{id:"a".repeat(32)},childRow(id,directory)])).toBe("foreign-charge");
});

test("a kernel mount point is a child mount of its parent only as the mounted root of a sibling",()=>{
 const parent=join(resolve("/pool"),"p","m"),hash="a".repeat(40),child=join(nativeStorageSiblingDirectoryV1(dirname(parent),hash),"m");
 expect(nativeStorageSiblingMountOfV1(parent,child)).toBe(true);
 expect(nativeStorageSiblingMountOfV1(parent,join(parent,"c","m"))).toBe(false);
 expect(nativeStorageSiblingMountOfV1(parent,parent)).toBe(false);
 expect(nativeStorageSiblingMountOfV1(parent,join(resolve("/pool"),"q-"+hash,"m"))).toBe(false);
 expect(nativeStorageSiblingMountOfV1(join("/pool","p"),child)).toBe(false);
});
