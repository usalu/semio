import assert from "node:assert/strict";
import { basename } from "node:path";

type Artifact = Readonly<{path:string;sha256:string|null;stagedPath?:string;stagedSha256?:string|null}>;
type Unit = Readonly<{message:Readonly<Record<string,unknown>>;artifacts:readonly Artifact[]}>;
/** 🧾️ Refuses unclosed or ambiguous diagnostic link observations. */
export function checkLinkEvidenceV1(receipt:Readonly<{status:number;cancelled:boolean;units:readonly Unit[]}>,reads:Readonly<{closed:boolean}>,expectedManifest?:string):Artifact {
 assert.equal(receipt.status,0,"Cargo status");assert.equal(receipt.cancelled,false,"Cargo cancellation");assert.equal(reads.closed,true,"Native read custody closure");
 const matches=receipt.units.flatMap(unit=>{const target=unit.message.target as {name?:unknown;kind?:unknown}|undefined,files=unit.message.filenames;if(unit.message.reason!=="compiler-artifact"||target?.name!=="semio_hub_wfc_component"||!Array.isArray(target.kind)||!target.kind.includes("cdylib")||!Array.isArray(files)||expectedManifest!==undefined&&unit.message.manifest_path!==expectedManifest)return [];return unit.artifacts.filter(a=>files.includes(a.path)&&basename(a.path)==="semio_hub_wfc_component.wasm"&&/[/\\]wasm32-wasip2[/\\]/u.test(a.path));});
 assert.equal(matches.length,1,"Unique WFC WASI artifact required");const artifact=matches[0]!;
 assert.ok(artifact.sha256&&/^[a-f0-9]{64}$/u.test(artifact.sha256),"Artifact digest required");assert.ok(artifact.stagedPath&&artifact.stagedSha256===artifact.sha256,"Exact staged component digest required");return artifact;
}
