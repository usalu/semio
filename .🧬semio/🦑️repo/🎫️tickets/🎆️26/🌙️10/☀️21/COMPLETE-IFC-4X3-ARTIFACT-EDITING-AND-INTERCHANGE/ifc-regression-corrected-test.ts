/** 🧾 Authenticates a changed test's preimage and computes the slices that depend on it. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import manifest from "./ifc-browser-suite.json";
import {browserSuiteFingerprint,browserSuiteFiles} from "./ifc-browser-suite-evidence.ts";

const digest=(bytes:Buffer)=>createHash("sha256").update(bytes).digest();

export async function inspectCorrectedBrowserTest(testName:string,preimageName:string){
  assert.ok(testName===basename(testName)&&manifest.files.includes(testName),"Corrected test must be a registered test file");
  assert.ok(preimageName===basename(preimageName)&&/^[A-Za-z0-9._-]+$/u.test(preimageName),"Preimage must be in the ticket generated directory");
  const root=import.meta.dirname,changed=resolve(root,testName);
  const old=await readFile(resolve(root,"🗑️generated",preimageName)),current=await readFile(changed);
  assert.notDeepEqual(old,current,"Corrected test has no change");
  const shared=[resolve(root,"ifc-browser-suite-evidence.ts"),resolve(root,"ifc-browser-release-sweep.ts")];
  const loaded=new Map<string,Buffer>([[changed,current]]);
  const manifestPath=resolve(root,"ifc-browser-suite.json");
  if(process.env.IFC_REGRESSION_ARCHIVED_SUITE==="1")loaded.set(manifestPath,Buffer.from(JSON.stringify(manifest,null,2)+"\n"));
  async function snapshot(preimage:Buffer){
    const files=new Map<string,Buffer>(),incoming=new Map<string,string[]>(),pending=[...browserSuiteFiles,...shared];
    for(let index=0;index<pending.length;index++){
      const path=pending[index]!;
      if(files.has(path))continue;
      assert.ok(path.startsWith(root+sep),"Regression import leaves the ticket");
      const bytes=path===changed?preimage:loaded.get(path)??await readFile(path);
      if(path!==changed)loaded.set(path,bytes);
      files.set(path,bytes);
      if(!path.endsWith(".ts"))continue;
      for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles){
        if(!entry.fileName.startsWith("./"))continue;
        const dependency=resolve(dirname(path),entry.fileName),callers=incoming.get(dependency)??[];
        callers.push(path);
        incoming.set(dependency,callers);
        pending.push(dependency);
      }
    }
    const hash=createHash("sha256").update(JSON.stringify(manifest));
    for(const path of [...files.keys()].sort()){
      hash.update(JSON.stringify(relative(root,path).split(sep).join("/")));
      hash.update(digest(files.get(path)!));
    }
    const affected=new Set<string>(),parents=[changed];
    for(let index=0;index<parents.length;index++){
      const path=parents[index]!;
      if(affected.has(path))continue;
      affected.add(path);
      parents.push(...incoming.get(path)??[]);
    }
    assert.ok(shared.every(path=>!affected.has(path)),"Corrected test affects shared release tooling");
    return {hash:hash.digest("hex"),affected};
  }
  const [before,after]=await Promise.all([snapshot(old),snapshot(current)]);
  if(process.env.IFC_REGRESSION_ARCHIVED_SUITE!=="1")assert.equal(after.hash,await browserSuiteFingerprint(),"Current suite calculation disagrees");
  const dependent=browserSuiteFiles.filter(path=>before.affected.has(path)||after.affected.has(path)).map(path=>relative(root,path));
  assert.ok(dependent.includes(testName));
  return {test:testName,previousCaseManifest:before.hash,currentCaseManifest:after.hash,affectedCases:dependent,
    previousTestSha256:digest(old).toString("hex"),correctedTestSha256:digest(current).toString("hex")};
}
