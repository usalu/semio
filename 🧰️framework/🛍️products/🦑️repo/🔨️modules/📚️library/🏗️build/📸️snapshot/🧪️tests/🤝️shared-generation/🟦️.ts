/** 🤝️ Contract: a generation a peer advanced while the caller waited is the caller's own only when the peer's journal read began at or after the arrival, ended consistent, and nothing else (a fresh run, named paths, another closure rule, an old verification, a base in update) asks for more.
 * @see ../../⏩️advance/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotStatV1,snapshotFingerprintV1} from "../../🟦️.ts";
import {snapshotClosureKeyV1,snapshotNamedInSyncV1,snapshotSharedAdvanceV1,type SnapshotBaseStateV1} from "../../⏩️advance/🟦️.ts";
import fixture from "./🔣️.json";

test("the shared generation is taken exactly when its journal read provably follows the arrival",()=>{
 const heavy:readonly string[]=["🔌️plugins"],roots=["🧰️framework"],closure=snapshotClosureKeyV1({...policy,roots:[...new Set([...policy.roots,...roots])]} as never,heavy);
 for(const entry of fixture.cases){
  const patch=entry.patch as Record<string,unknown>,state=patch.absent===true?undefined:Object.fromEntries(Object.entries({version:1,cursor:{},changelogFrom:1,workspaceRoots:roots,closure,...fixture.base,...patch,...patch.verifiedAtMs===undefined?{}:{verifiedAtMs:fixture.nowMs+(patch.verifiedAtMs as number)}}).filter(([,value])=>value!==null)) as unknown as SnapshotBaseStateV1;
  const got=snapshotSharedAdvanceV1(state,fixture.arrivedMs,{heavy,...entry.request},policy as never,()=>fixture.nowMs);
  expect(got===undefined?null:{generation:got.generation,pending:got.pending},entry.name).toEqual(entry.shared);
 }
});

test("a named path keeps the shared generation only while the live file is exactly what the snapshot holds",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"named-in-sync-"));
 try{
  const file=join(root,"a.txt"),manifest=join(root,"manifest.json");
  writeFileSync(file,"one");
  const write=(entries:Record<string,unknown>)=>writeFileSync(manifest,JSON.stringify({version:1,open:false,entries}));
  const held=snapshotFingerprintV1(snapshotStatV1(file)!);
  write({"a.txt":[held,null]});
  expect(snapshotNamedInSyncV1(root,manifest,["a.txt"],[],policy as never)).toBe(true);
  expect(snapshotNamedInSyncV1(root,manifest,["ghost.txt"],[],policy as never)).toBe(true);
  expect(snapshotNamedInSyncV1(root,manifest,["node_modules/x.js"],[],policy as never)).toBe(true);
  writeFileSync(file,"one and more");
  expect(snapshotNamedInSyncV1(root,manifest,["a.txt"],[],policy as never)).toBe(false);
  write({});
  expect(snapshotNamedInSyncV1(root,manifest,["a.txt"],[],policy as never)).toBe(false);
  write({"ghost.txt":[held,null]});
  expect(snapshotNamedInSyncV1(root,manifest,["ghost.txt"],[],policy as never)).toBe(false);
  expect(snapshotNamedInSyncV1(root,join(root,"missing.json"),["a.txt"],[],policy as never)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
