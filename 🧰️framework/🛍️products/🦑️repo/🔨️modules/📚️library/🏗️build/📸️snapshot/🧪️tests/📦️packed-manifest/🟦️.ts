import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {testScratchRootV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {BUILD_TEXTS_V1} from "../../../📖️texts/🟦️.ts";
import {isRepoErrorOfV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {snapshotRequirePackedManifestV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

/** 📦️ Contract: a closed manifest file whose bytes the packed reader refuses (`snapshot.invalid-packed-json-table`) is restated as the invalid snapshot entry, one that reads but is not closed stays the closed-manifest refusal, and a closed one is accepted; each file is also read by `JSON.parse`, the independent oracle of what is well formed.
 * @see ../../🟦️.ts */
test("the packed manifest reader classifies a refused table by its catalog key",()=>{
 const root=mkdtempSync(join(testScratchRootV1("snapshot-packed"),"manifest-"));
 try{
  vectors.forEach((row,index)=>{
   const path=join(root,`${index}.json`);writeFileSync(path,row.text);
   const wellFormed=(()=>{try{JSON.parse(row.text);return true;}catch{return false;}})();
   expect(wellFormed,row.name).toBe(row.wellFormed);
   if(row.outcome==="accepted"){expect(snapshotRequirePackedManifestV1(path).entries.size,row.name).toBe(row.entries);return;}
   let caught:unknown;try{snapshotRequirePackedManifestV1(path);}catch(error){caught=error;}
   expect(isRepoErrorOfV1(caught,BUILD_TEXTS_V1,row.outcome),row.name).toBe(true);
  });
 }finally{rmSync(root,{recursive:true,force:true});}
});
