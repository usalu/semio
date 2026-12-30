import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir,mkdtemp,readdir,rm,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { snapshotHeldViewV1,snapshotRootOfEnvironmentV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧷️origin/🟨️.mjs";
import { snapshotPreparationChildEnvironmentV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪶️preparation/🟦️.ts";
import { bootstrapRepoCommandV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🚪️command/🟦️.ts";
import { bimReleaseEvidenceRequestedV1, readBimReleaseEvidenceV1, stageBimReleaseEvidenceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧾️bim-evidence/🟦️.ts";
import vectors from "./bim-native-handoff.vectors.json";

for(const row of vectors) test(row.label,()=>{
  using db = new Database(":memory:");
  const oracle = db.query("SELECT ?1='1' AND ?2='release' AND ?3 AS selected")
    .get(row.flag??"",row.mode,Number(row.components.includes("bim"))) as {selected:number};
  const select = () => bimReleaseEvidenceRequestedV1(row.flag,row.mode,row.components);
  if(row.invalid)expect(select).toThrow();
  else {
    expect(Boolean(oracle.selected)).toBe(row.enabled);
    expect(select()).toBe(row.enabled);
  }
});

test("commits bounded compiler evidence after capture and refuses tampering",async()=>{
  const workspace=await mkdtemp(join(import.meta.dirname,"🗑️generated","bh-")),state=join(workspace,".cache");
  const sourceOrigin=join(workspace,"lane"),sourceRoot=join(workspace,"cut"),manifest=join(sourceRoot,"Cargo.toml");
  const provenance=Buffer.from("issued compiler receipt"),provenanceSha256=createHash("sha256").update(provenance).digest("hex");
  const controller=new AbortController(),signal=controller.signal;
  const data={sourceRoot,sourceOrigin,manifest,sourceDigest:"a".repeat(64),provenance,provenanceSha256,
    componentSha256:"b".repeat(64),componentReceiptSha256:"c".repeat(64)};
  try {
    await mkdir(state);
    const staged=await stageBimReleaseEvidenceV1(workspace,data,signal);
    await expect(readBimReleaseEvidenceV1(workspace,signal)).rejects.toThrow();
    await staged.publish();
    await staged.discard();
    const actual=await readBimReleaseEvidenceV1(workspace,signal);
    expect(actual.sourceOrigin).toBe(sourceOrigin);
    expect(actual.provenanceSha256).toBe(provenanceSha256);
    expect(await Bun.file(actual.provenance).text()).toBe(provenance.toString());
    const duplicate=await stageBimReleaseEvidenceV1(workspace,data,signal);
    try { await expect(duplicate.publish()).rejects.toThrow(); } finally { await duplicate.discard(); }
    await writeFile(actual.provenance,"changed compiler receipt");
    await expect(readBimReleaseEvidenceV1(workspace,signal)).rejects.toThrow();
    const abandoned=await stageBimReleaseEvidenceV1(workspace,data,signal);
    controller.abort(new Error("cancelled capture"));
    await expect(abandoned.publish()).rejects.toThrow();
    await abandoned.discard();
    expect(await readdir(state)).toEqual(["bim-compiler"]);
  } finally { await rm(workspace,{recursive:true,force:true}); }
});

test("concurrent completions publish exactly one capture without deleting it",async()=>{
  const workspace=await mkdtemp(join(import.meta.dirname,"🗑️generated","bh-")),state=join(workspace,".cache");
  const sourceOrigin=join(workspace,"lane"),sourceRoot=join(workspace,"cut"),manifest=join(sourceRoot,"Cargo.toml");
  const signal=new AbortController().signal;
  const stage=(text:string)=>{
    const provenance=Buffer.from(text),provenanceSha256=createHash("sha256").update(provenance).digest("hex");
    return stageBimReleaseEvidenceV1(workspace,{sourceRoot,sourceOrigin,manifest,sourceDigest:"a".repeat(64),provenance,
      provenanceSha256,componentSha256:"b".repeat(64),componentReceiptSha256:"c".repeat(64)},signal);
  };
  try {
    await mkdir(state);
    const captures=await Promise.all([stage("first owned capture"),stage("second owned capture")]);
    try {
      const commits=await Promise.allSettled(captures.map(capture=>capture.publish()));
      const winner=commits.findIndex(result=>result.status==="fulfilled");
      expect(commits.filter(result=>result.status==="fulfilled")).toHaveLength(1);
      const proof=await readBimReleaseEvidenceV1(workspace,signal);
      expect(await Bun.file(proof.provenance).text()).toBe(["first owned capture","second owned capture"][winner]);
    } finally { await Promise.all(captures.map(capture=>capture.discard())); }
    expect(await readdir(state)).toEqual(["bim-compiler"]);
  } finally { await rm(workspace,{recursive:true,force:true}); }
});

test("snapshot binding carries the opt-in to a fixed live workspace state directory",async()=>{
  const base=await mkdtemp(join(import.meta.dirname,"🗑️generated","bh-"));
  const liveRoot=join(base,"live"),snapshotRoot=join(base,"lane"),state=join(liveRoot,".cache");
  try {
    await Promise.all([mkdir(state,{recursive:true}),mkdir(snapshotRoot)]);
    const preparation=snapshotPreparationChildEnvironmentV1({SEMIO_BIM_RELEASE_EVIDENCE:"1",SEMIO_MACHINE_STATE_DIRECTORY:state});
    const held=snapshotHeldViewV1({mode:"root",digest:"sha256:"+"a".repeat(64),liveRoot,snapshotRoot},base,"lane",preparation);
    const [,args,child]=bootstrapRepoCommandV1(snapshotRoot,["run","bim-build"],{...preparation,...held.environment});
    expect(args).toEqual(["run","bim-build"]);
    expect(child.SEMIO_MACHINE_STATE_DIRECTORY).toBe(state);
    expect(child.SEMIO_WORKSPACE_ROOT).toBe(snapshotRoot);
    expect(snapshotRootOfEnvironmentV1(child)).toBe(snapshotRoot);
    expect(bimReleaseEvidenceRequestedV1(child.SEMIO_BIM_RELEASE_EVIDENCE,"release",["bim"])).toBe(true);
  } finally { await rm(base,{recursive:true,force:true}); }
});
