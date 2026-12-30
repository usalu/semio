/** 🔍 Fingerprints the regression suite and local source modules that its browser cases import. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import manifest from "./ifc-browser-suite.json";

const root=import.meta.dirname;
export const browserSuiteFiles=manifest.files.map(name=>resolve(root,name));
export async function browserSuiteFingerprint():Promise<string> {
  const sources=new Map<string,Buffer>();
  const pending=[...browserSuiteFiles,import.meta.path,resolve(root,"ifc-browser-release-sweep.ts")];
  for(let index=0;index<pending.length;index++){
    const path=pending[index]!;
    if(sources.has(path))continue;
    assert.ok(path.startsWith(root+sep),"Regression import leaves the ticket");
    const bytes=await readFile(path);
    sources.set(path,bytes);
    if(!path.endsWith(".ts"))continue;
    for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles){
      if(entry.fileName.startsWith("./"))pending.push(resolve(dirname(path),entry.fileName));
    }
  }
  const hash=createHash("sha256").update(JSON.stringify(manifest));
  for(const path of [...sources.keys()].sort()){
    hash.update(JSON.stringify(relative(root,path).split(sep).join("/")));
    hash.update(createHash("sha256").update(sources.get(path)!).digest());
  }
  return hash.digest("hex");
}
