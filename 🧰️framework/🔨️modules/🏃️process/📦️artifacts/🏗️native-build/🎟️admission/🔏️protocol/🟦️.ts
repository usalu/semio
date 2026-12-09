import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";

const annotations=new Set(["description","title","$comment"]);

/** 🧮️ Renders a JSON value with sorted keys and without annotation strings, so formatting, ordering and prose edits keep the same bytes.
 * @see ../🧬️schema/🔣️.json (`WireProtocolV1`) */
export function admissionCanonicalJsonV1(value:unknown):string{
 if(Array.isArray(value))return`[${value.map(admissionCanonicalJsonV1).join(",")}]`;
 if(value!==null&&typeof value==="object")return`{${Object.entries(value).filter(([key,item])=>!(annotations.has(key)&&typeof item==="string")).sort(([a],[b])=>a<b?-1:a>b?1:0).map(([key,item])=>`${JSON.stringify(key)}:${admissionCanonicalJsonV1(item)}`).join(",")}}`;
 return JSON.stringify(value);
}

/** 🔏️ Hashes the wire definitions of an admission schema document: the protocol one generation of the broker and the wrapper speak. */
export function admissionProtocolDigestV1(document:Readonly<{definitions:Readonly<Record<string,unknown>>}>=schema):string{
 const names=(document.definitions.WireProtocolV1 as {const:readonly string[]}).const;
 return createHash("sha256").update(admissionCanonicalJsonV1(Object.fromEntries(names.map(name=>[name,document.definitions[name]])))).digest("hex");
}

/** 🏷️ The protocol of the code running in this process, fixed when the module loaded. */
export const ADMISSION_PROTOCOL_DIGEST_V1=admissionProtocolDigestV1();

/** 📜️ Reads the protocol a scheduler manifest declares, or undefined when it declares none. */
export function admissionProtocolOfManifestV1(text:string):string|undefined{
 const document=runtimeParseTomlV1(text) as {package?:{metadata?:{semio?:{admission?:{protocol?:unknown}}}}},value=document.package?.metadata?.semio?.admission?.protocol;
 return typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value)?value:undefined;
}

/** 🛡️ Requires the protocol of the running broker to equal the protocol the selected scheduler manifest declares. Unrelated edits of the schema file never matter: only the manifest, which is the compiler source generation, is read. */
export function requireAdmissionProtocolAtManifestV1(manifest:string,read:(path:string)=>string=path=>readFileSync(path,"utf8"),running:string=ADMISSION_PROTOCOL_DIGEST_V1):void{
 let declared:string|undefined;
 try{declared=admissionProtocolOfManifestV1(read(resolve(manifest)));}catch{throw refuseNativeBuildV1("failed","admission.selected-scheduler-manifest-is-unavailable");}
 if(declared===undefined)throw refuseNativeBuildV1("failed","admission.selected-scheduler-manifest-declares-no-admission-protoc");
 if(declared!==running)throw refuseNativeBuildV1("invalid","admission.running-broker-protocol-differs-from-selected-compiler",{running:String(running.slice(0,12)),declared:String(declared.slice(0,12))});
}
