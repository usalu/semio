import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {RepositoryArtifactGroupMemberV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

type Generation=Readonly<{version:1;artifacts:readonly Readonly<{path:string;owner:string;files:readonly Readonly<{path:string;sha256:string;bytes:number}>[]}>[]}>;
/** 🧾️ Compares receipt DATA to the independently inspected held group; caller retains custody and rechecks. */
export function assertArtifactGenerationMatchV1(value:unknown,members:readonly RepositoryArtifactGroupMemberV1[]):void{
 if(validateJsonSchemaSubset(schema,value).length||!Array.isArray(members))throw Error("Exact artifact generation data required");
 const artifacts=(value as Generation).artifacts;if(artifacts.length!==members.length)throw Error("Exact artifact generation members required");
 const byPath=new Map(members.map(member=>[member.path,member]));if(byPath.size!==members.length)throw Error("Distinct artifact generation members required");
 const seen=new Set<string>();for(const artifact of artifacts){const member=byPath.get(artifact.path);if(seen.has(artifact.path)||!member||member.owner!==artifact.owner||!member.fileDigests||!member.fileBytes)throw Error("Exact artifact generation owner required");seen.add(artifact.path);
  const names=new Set<string>();for(const file of artifact.files){if(names.has(file.path)||file.path.includes("\\")||file.path.includes(":")||file.path.split("/").some(part=>!part||part==="."||part==="..")||!Object.hasOwn(member.fileDigests,file.path)||!Object.hasOwn(member.fileBytes,file.path)||member.fileDigests[file.path]!==file.sha256||member.fileBytes[file.path]!==file.bytes)throw Error("Exact artifact generation files required");names.add(file.path);}
  if(!names.has(".semio-artifact.json")||Object.keys(member.fileDigests).length!==names.size||Object.keys(member.fileBytes).length!==names.size)throw Error("Complete artifact generation inventory required");
 }
}
