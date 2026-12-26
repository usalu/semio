/** 📥️ Decodes the link text a guest asks the host to resolve. */
import { parseArtifactLink, type ArtifactLink } from "../🧬️schema/🟦️.ts";
import { decodeJsonSyntax, type JsonSyntaxNode } from "../../../../🎒️pack/🔤️json/📥️decode/🟦️.ts";

/** 🔢️ Retains native u64 link metadata and refuses duplicate JSON members. */
export async function readLinkedArtifactJson(bytes: Uint8Array, signal: AbortSignal): Promise<ArtifactLink> {
 const syntax = await decodeJsonSyntax(new TextDecoder("utf-8",{fatal:true}).decode(bytes),"Reject",{maximumBytes:16384,maximumNodes:64,maximumDepth:8,chunk:4096,cancelled:()=>signal.aborted,progress:()=>{},yield:()=>new Promise(resolve=>globalThis.setTimeout(resolve,0))});
 function value(node: JsonSyntaxNode): unknown {
  switch(node.kind){
   case "null": return null;
   case "boolean": case "string": return node.value;
   case "number": if(!/^-?(0|[1-9][0-9]*)$/.test(node.text))throw Error("link-read.integer-required");return BigInt(node.text);
   case "array": return node.items.map(value);
   case "object": return Object.fromEntries(node.members.map(member=>[member.name,value(member.value)]));
  }
 }
 return parseArtifactLink(value(syntax));
}
