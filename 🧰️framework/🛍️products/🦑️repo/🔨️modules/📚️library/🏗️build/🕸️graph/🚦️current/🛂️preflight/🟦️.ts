import{readFile}from"node:fs/promises";
import{readFileSync}from"node:fs";
import{join}from"node:path";

/** 🩺️ Validates the canonical test aggregate before examining any graph generation. */
export async function preflightGraphGenerationV1(root:string){const{canonicalTestAggregatePolicyV1:policy,requireCanonicalTestAggregateV1}=await import("../../../../⚡️caching/🗂️suites/🧮️aggregate/🟦️.ts");let text:string;try{text=await readFile(join(root,policy.root,"📋️project.json"),"utf8");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}requireCanonicalTestAggregateV1(JSON.parse(text),policy.root,path=>readFileSync(join(root,path),"utf8"));}

