import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "bun:test";
import { build } from "esbuild";
import { sidecarRuntimeFilesV1, sidecarRuntimeKeepV1, sidecarRuntimeKeptV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧮️closure/🌳️runtime/🟦️.ts";
import fixture from "./gis-sidecar-runtime-law.json";

test("the sidecar watches only the bundled sources for its role", async () => {
  const custody = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
  mkdirSync(custody,{recursive:true});
  const folder=mkdtempSync(join(custody,"sidecar-runtime-"));
  try {
    for(const [name,source] of Object.entries(fixture.files))writeFileSync(join(folder,name),source);
    const entries=[join(folder,"main.ts")], external=(importer,path,dynamic)=>importer===entries[0]&&dynamic&&path===join(folder,"other.ts");
    const result=await sidecarRuntimeFilesV1({entries,root:folder,timeoutMilliseconds:5000,external});
    assert.ok("files" in result,JSON.stringify(result));
    const actual=[...result.files].map(path=>relative(folder,path)).sort();
    const reference=await build({entryPoints:entries,absWorkingDir:folder,bundle:true,write:false,metafile:true,platform:"node",plugins:[{name:"role",setup(context){context.onResolve({filter:/other/},entry=>external(entry.importer,resolve(dirname(entry.importer),entry.path),entry.kind==="dynamic-import")?{path:entry.path,external:true}:undefined)}}]});
    const expected=[...new Set(Object.values(reference.metafile.outputs).flatMap(output=>Object.keys(output.inputs)))].sort();
    assert.deepEqual(actual,fixture.contributing);
    assert.deepEqual(actual,expected);
    const keep=join(folder,"kept.json");
    sidecarRuntimeKeepV1(keep,result.files);
    assert.deepEqual(sidecarRuntimeKeptV1(keep,entries),result.files);
    writeFileSync(join(folder,"active.ts"),"export const active=37;");
    assert.equal(sidecarRuntimeKeptV1(keep,entries),undefined);
    writeFileSync(entries[0], 'import "./missing";');
    const invalid=await sidecarRuntimeFilesV1({entries,root:folder,timeoutMilliseconds:5000,external});
    assert.ok("problem" in invalid);
  } finally { rmSync(folder,{recursive:true,force:true}); }
});
