import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import receiverSchema from "./🧬️receiver.json" with { type: "json" };
import schema from "./🧬️schema.json" with { type: "json" };
import { generatedCargoComponentModelTargetV1 } from "../../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🧬️generated/🟨️.mjs";

/** 📜️ Describes the verified inputs and derived target of one component-model build. */
export type McpModelRequestV1 = Readonly<{
  version: 1;
  sourceDigest: string;
  catalogDigest: string;
  pluginId: string;
  cratePath: string;
  packageName: string;
  mode: "prototype" | "release";
  target: string;
}>;

/** 🎯️ Selects the authored Cargo component-model target for one package and mode. */
export function mcpComponentModelTargetV1(packageName: string, mode: McpModelRequestV1["mode"]): string {
  return `${packageName}:${generatedCargoComponentModelTargetV1.name}:${mode}`;
}

/** 🔎️ Parses the closed wire shape and checks that its target follows from its package and mode. */
export function parseMcpModelRequestV1(value: unknown): McpModelRequestV1 {
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Invalid component model request");
  const row = value as McpModelRequestV1;
  if (row.target !== mcpComponentModelTargetV1(row.packageName, row.mode)) throw Error("Exact component model target required");
  return Object.freeze({ ...row });
}

/** 📬️ Parses the bounded closed model receiver frame without granting authority. */
export function parseMcpModelReceiverFrameV1(text:string):Readonly<{version:1;catalogPath:string;request:McpModelRequestV1}>{
 if(typeof text!=="string"||Buffer.byteLength(text,"utf8")>4096)throw Error("Bounded component model frame required");
 let value:unknown;try{value=JSON.parse(text);}catch{throw Error("Invalid component model frame");}
 if(validateJsonSchemaSubset(receiverSchema,value).length)throw Error("Invalid component model frame");
 const row=value as {catalogPath:string;request:unknown};return Object.freeze({version:1,catalogPath:row.catalogPath,request:parseMcpModelRequestV1(row.request)});
}
