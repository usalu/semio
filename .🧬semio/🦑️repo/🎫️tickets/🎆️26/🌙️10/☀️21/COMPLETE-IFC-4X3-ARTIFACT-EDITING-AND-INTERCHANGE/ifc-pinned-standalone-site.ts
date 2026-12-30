/** 🔏 Reads an authenticated Pages package once for local browser serving. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,realpath} from "node:fs/promises";
import {join,resolve} from "node:path";
import {verifyStandaloneIfcAssets} from "./ifc-standalone-split-inventory.ts";

const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

export async function readPinnedStandaloneIfcSite(directory:string,expected:string):Promise<Map<string,Buffer>> {
  assert.match(expected,/^[a-f0-9]{64}$/u);
  const root=resolve(directory);
  assert.equal(await realpath(root),root);
  const manifestPath=join(root,".ifc-poc.json");
  assert.ok((await lstat(manifestPath)).isFile());
  const raw=await readFile(manifestPath);
  assert.equal(digest(raw),expected,"IFC Pages manifest pin");
  const manifest=JSON.parse(raw.toString("utf8"));
  assert.equal(manifest.version,1);
  assert.equal(manifest.build,"ifc-proof-of-concept");
  assert.ok(Array.isArray(manifest.files));
  const result=new Map<string,Buffer>();
  for(const row of manifest.files){
    assert.match(row.path,/^[A-Za-z0-9_.-]+$/u);
    assert.ok(!result.has(row.path));
    const file=join(root,row.path);
    assert.ok(file.length<=256&&(await lstat(file)).isFile());
    const bytes=await readFile(file);
    assert.equal(bytes.length,row.bytes,row.path);
    assert.equal(digest(bytes),row.sha256,row.path);
    result.set(row.path,bytes);
  }
  verifyStandaloneIfcAssets(result);
  return result;
}
