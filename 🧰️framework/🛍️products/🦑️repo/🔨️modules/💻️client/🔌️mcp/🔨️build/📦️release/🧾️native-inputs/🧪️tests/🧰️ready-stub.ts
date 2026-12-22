import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import type {ReadyNativeInputsV1} from "../🟦️.ts";

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 🧪️ TEST STUB of the readiness sidecar's `readyNativeInputRecordV1` and `readyNativeInputDigestV1` (landed by a sibling session): root-relative inputs inside the root, and the sha256 of path and content of each. Production code loads the real pair through `loadReadyNativeInputsV1`. */
export const readyStubV1:ReadyNativeInputsV1={
 digest:(tree,inputs)=>sha(inputs.map(path=>{let bytes="";try{bytes=readFileSync(join(tree,...path.split("/")),"utf8");}catch{bytes="\u0000missing";}return `${path}\u0000${sha(bytes)}`;}).join("\n")),
 record:({root,source,sources})=>{const inputs=[...new Set(sources.filter(path=>path.startsWith(root+"/")).map(path=>path.slice(root.length+1)))].sort();return {version:1,source,inputs,digest:readyStubV1.digest(root,inputs)};},
};
