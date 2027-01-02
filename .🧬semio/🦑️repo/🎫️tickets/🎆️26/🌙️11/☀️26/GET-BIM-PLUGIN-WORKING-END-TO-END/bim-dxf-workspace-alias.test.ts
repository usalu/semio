import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve, sep } from "node:path";
import { test } from "bun:test";
import { deriveBimDxfWorkspaceAliasReviewV1 } from "./bim-stage-dxf-workspace-alias.ts";
import { successorSourceLayers } from "./bim-release-successor.ts";
import { repairedSuccessorSourceLayersV1 } from "./bim-repaired-release-layers.ts";

test("the repaired DXF review adds the exact missing workspace alias without rebasing existing changes",async()=>{
  const result=await deriveBimDxfWorkspaceAliasReviewV1(import.meta.dirname,new AbortController().signal);
  const original=JSON.parse(await readFile(join(import.meta.dirname,"bim-dxf-cargo-layer-review-1739.json"),"utf8"));
  assert.deepEqual(result.review.changes.slice(0,-1),original.changes);
  assert.equal(result.review.dependencyMode,"cargo");
  assert.equal(result.review.changes.length,24);
  const current=Bun.TOML.parse(result.manifest) as any;
  const before=Bun.TOML.parse(await readFile(join(result.sourceRoot,result.row.path),"utf8")) as any;
  const alias=current.workspace.dependencies["semio-framework-value"];
  assert.ok(alias && typeof alias.path==="string");
  delete current.workspace.dependencies["semio-framework-value"];
  assert.deepEqual(current,before);
  const installed=resolve(result.sourceRoot,dirname(result.row.path),alias.path,"Cargo.toml");
  const actual=Bun.TOML.parse(await readFile(installed,"utf8")) as any;
  assert.equal(actual.package.name,"semio-framework-value");
  assert.equal(relative(result.sourceRoot,installed).split(sep).join("/"),"🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust/Cargo.toml");
  assert.equal(Bun.SHA256.hash(result.manifest,"hex"),result.row.after);
});

test("the repaired release selector changes exactly one reviewed ancestor",async()=>{
  const folder=import.meta.dirname;
  const selection=JSON.parse(await readFile(join(folder,"🗑️generated","bim-release-selection-r09.json"),"utf8"));
  const baseline=successorSourceLayers(folder,selection.reviewPin);
  const repaired=repairedSuccessorSourceLayersV1(folder,selection.reviewPin);
  assert.deepEqual(repaired.map(row=>row.output),baseline.map(row=>row.output));
  assert.deepEqual(repaired.filter((_,index)=>index!==1),baseline.filter((_,index)=>index!==1));
  assert.notEqual(repaired[1]!.reviewPin,baseline[1]!.reviewPin);
  assert.equal(Bun.SHA256.hash(await readFile(repaired[1]!.review),"hex"),repaired[1]!.reviewPin);
});
