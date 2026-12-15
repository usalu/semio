import{expect,test}from"bun:test";
import{existsSync,readdirSync}from"node:fs";
import{join}from"node:path";
import{privateRepositoryWorkspaceV1}from"../🟦️.ts";
import{nativeStorageBackendsV1,selectedNativeStorageDeclarationV1}from"../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";

const repository=await privateRepositoryWorkspaceV1();
const owning=(directory:string):string[]=>nativeStorageBackendsV1.filter(backend=>existsSync(join(directory,backend.backingFilename))).map(backend=>backend.id);

/** 🧫️ Pins that every backing file a fresh private repository carries belongs to the backend the machine selects, never to another one: a partition seeded for one backend while another is selected makes the opener refuse with "belongs to another backend".
 * @see ../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/♻️groups/🟦️.ts */
test("a fresh private repository holds only backing files of the selected backend",()=>{
 const selected=selectedNativeStorageDeclarationV1().id,partitions=join(repository.root,".cache","b");
 for(const name of existsSync(partitions)?readdirSync(partitions):[]){const owners=owning(join(partitions,name));expect(owners.every(id=>id===selected),name+": "+owners.join(",")+" (selected "+selected+")").toBe(true);}
});
