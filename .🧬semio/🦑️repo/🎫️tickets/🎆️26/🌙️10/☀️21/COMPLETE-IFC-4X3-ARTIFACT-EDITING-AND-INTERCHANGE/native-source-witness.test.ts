/** 🧪 Controlled IFC bytes exercise parser and digest; they do not prove mounted custody. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
import expectedSchema from "./ifc-created-roundtrip-oracle.schema.json";
import cases from "./native-source-witness-cases.json";
import {witnessNativeSourcesV1} from "./native-source-witness";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import {createWebIfcOracleV1} from "./native-source-webifc";
const bytes=()=>readFile(new URL("./native-source-witness.fixture.ifc",import.meta.url));
const hash=async(b:Uint8Array)=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",b))).map(x=>x.toString(16).padStart(2,"0")).join("");
test("controlled bytes are independently parsed and match the issued digest and wall identity",async()=>{
 const b=await bytes(), digest=await hash(b), oracle=createWebIfcOracleV1();
 expect(new Ajv().validate(expectedSchema,cases.expected)).toBe(true);
 const result=await witnessNativeSourcesV1(cases.expected,{bytes:b,sha256:digest},{bytes:b,sha256:digest},oracle,new AbortController().signal);
 expect(result.sha256).toBe(digest); expect(result.size).toBe(b.length);
 for(const bad of cases.invalid) await expect(witnessNativeSourcesV1({...cases.expected,[bad.field]:bad.value} as any,{bytes:b,sha256:digest},{bytes:b,sha256:digest},oracle,new AbortController().signal)).rejects.toThrow();
});
test("reject digest disagreement, modified bytes, excessive input and cancellation",async()=>{
 const b=await bytes(), digest=await hash(b),oracle=createWebIfcOracleV1();
 await expect(witnessNativeSourcesV1(cases.expected,{bytes:b,sha256:digest},{bytes:b,sha256:"0".repeat(64)},oracle,new AbortController().signal)).rejects.toThrow();
 const changed=b.slice();changed[0]^=1;
 await expect(witnessNativeSourcesV1(cases.expected,{bytes:changed,sha256:digest},{bytes:b,sha256:digest},oracle,new AbortController().signal)).rejects.toThrow();
 await expect(witnessNativeSourcesV1(cases.expected,{bytes:changed,sha256:await hash(changed)},{bytes:b,sha256:digest},oracle,new AbortController().signal)).rejects.toThrow();
 await expect(witnessNativeSourcesV1(cases.expected,{bytes:new Uint8Array(16*1024*1024+1),sha256:digest},{bytes:b,sha256:digest},oracle,new AbortController().signal)).rejects.toThrow();
 const c=new AbortController(); c.abort(Error("cancelled"));
 await expect(witnessNativeSourcesV1(cases.expected,{bytes:b,sha256:digest},{bytes:b,sha256:digest},oracle,c.signal)).rejects.toThrow("cancelled");
});
test("a stalled neutral oracle observes the deadline",async()=>{
 const b=await bytes(),digest=await hash(b); let aborted=false;
 const oracle={inspect(_b:Uint8Array,_e:unknown,signal:AbortSignal){signal.addEventListener("abort",()=>aborted=true);return new Promise<never>(()=>{})}};
 await expect(witnessNativeSourcesV1(cases.expected,{bytes:b,sha256:digest},{bytes:b,sha256:digest},oracle,new AbortController().signal,25)).rejects.toThrow();
 expect(aborted).toBe(true);
});

test("pinned WebIFC assets reject corruption and unknown names",async()=>{
 const b=await readFile(new URL("./🗑️generated/web-ifc-proof/package.json",import.meta.url));
 expect(()=>assertWebIfcIntegrityV1("package.json",b)).not.toThrow();
 const changed=b.slice();changed[0]^=1;
 expect(()=>assertWebIfcIntegrityV1("package.json",changed)).toThrow("oracle.integrity");
 expect(()=>assertWebIfcIntegrityV1("other",b)).toThrow("oracle.integrity");
});

test("rejects an oracle that mutates the owned snapshot",async()=>{
 const b=await bytes(),digest=await hash(b);
 const oracle={async inspect(input:Uint8Array){input[0]^=1;return {...cases.expected,type:"IFCWALL",matches:1}}};
 await expect(witnessNativeSourcesV1(cases.expected,{bytes:b,sha256:digest},{bytes:b,sha256:digest},oracle,new AbortController().signal)).rejects.toThrow("source.digest");
});
