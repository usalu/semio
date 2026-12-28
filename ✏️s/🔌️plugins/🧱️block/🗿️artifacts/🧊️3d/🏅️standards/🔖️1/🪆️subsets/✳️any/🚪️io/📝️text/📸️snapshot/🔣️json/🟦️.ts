/** 🔣️ Physical Block 3D snapshot JSON codec. */
import {parseBlock3dSnapshot, type Block3dSnapshot} from "../../../../🧬️schema/📸️snapshot/🟦️.ts";
import { decodeJsonSyntax, JsonSyntaxError, type JsonSyntaxNode, type JsonSyntaxProgress } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/📦️packages/🟦️typescript/🟦️.ts";
import * as p from "@semio-tech/block-js/schema/document-fields/scalar";
import * as sharedJson from "@semio-tech/block-js/schema/document-fields/io/json";

function jsonGeometry(value:any,decode:boolean):void{
 const scalar=(word:any)=>decode?sharedJson.word(word):sharedJson.out(p.word(word));
 const fields=(record:any,arrays:readonly string[],single:string)=>{for(const key of arrays)if(record[key]!==undefined){if(!Array.isArray(record[key]))throw Error("Block3d JSON vector differs");record[key]=record[key].map(scalar)}if(record[single]!==undefined)record[single]=scalar(record[single])};
 if(value.vortices!==undefined){if(!Array.isArray(value.vortices))throw Error("Block3d JSON vortices differ");for(const vortex of value.vortices)fields(vortex,["position","direction"],"radius")}
 if(value.camera3d!==undefined)fields(value.camera3d,["position","target"],"zoom");
}

/** 🔣️ Emit the actual owner with exact Binary64Transport at authored geometry roles. */
export function block3dSnapshotToJsonText(value:Block3dSnapshot):string{const owned=parseBlock3dSnapshot(value);jsonGeometry(owned,false);return JSON.stringify(owned)}

const maximumDocumentBytes = 8 * 1024 * 1024;
const maximumDepth = 128;
const batch = 4096;

/** 🕹️ Supplies optional cancellation, byte progress, and scheduling for a Block3D document read. */
export interface Block3dJsonReadOptions {
  signal?: AbortSignal;
  onProgress?: (progress: JsonSyntaxProgress) => void;
  yield?: () => Promise<void>;
}

function* documentValue(node: JsonSyntaxNode): Generator<void, unknown> {
  yield;
  switch (node.kind) {
    case "null": return null;
    case "boolean":
    case "string": return node.value;
    case "number": {
      const value = Number(node.text);
      if (!Number.isFinite(value)) throw new RangeError("Block3D JSON number is out of range");
      return value;
    }
    case "array": {
      const value: unknown[] = [];
      for (const item of node.items) value.push(yield* documentValue(item));
      return value;
    }
    case "object": {
      const value: Record<string, unknown> = {};
      for (const member of node.members) {
        const entry = yield* documentValue(member.value);
        Object.defineProperty(value, member.name, { value: entry, enumerable: true, writable: true, configurable: true });
      }
      return value;
    }
  }
}

/** 📥️ Validates bounded, unambiguous JSON before admitting the exact Block3D snapshot. */
export async function block3dSnapshotFromJsonText(text: string, options: Block3dJsonReadOptions = {}): Promise<Block3dSnapshot> {
  const { signal, onProgress, yield: schedule = () => new Promise(resolve => setTimeout(resolve, 0)) } = options;
  const syntax = await decodeJsonSyntax(text, "Reject", {
    maximumBytes: maximumDocumentBytes, maximumNodes: maximumDocumentBytes, maximumDepth, chunk: batch,
    cancelled: () => signal?.aborted ?? false, progress: progress => onProgress?.(progress), yield: schedule,
  });
  const reader = documentValue(syntax);
  let count = 0;
  let step = reader.next();
  while (!step.done) {
    if (++count % batch === 0) {
      await schedule();
      if (signal?.aborted) throw new JsonSyntaxError("cancelled", text.length, "Block3D JSON operation cancelled");
    }
    step = reader.next();
  }
  if (signal?.aborted) throw new JsonSyntaxError("cancelled", text.length, "Block3D JSON operation cancelled");
  jsonGeometry(step.value, true);
  return parseBlock3dSnapshot(step.value);
}
