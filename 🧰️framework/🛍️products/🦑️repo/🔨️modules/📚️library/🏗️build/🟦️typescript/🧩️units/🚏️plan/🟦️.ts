import {createHash} from "node:crypto";
import {isAbsolute} from "node:path";
import {captureOwnedCommandResultV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../⏱️profile/🟨️.mjs";
import type {TypeScriptImportsV1,TypeScriptUnitPlanV1,TypeScriptUnitsDocumentV1} from "../🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

const worker=schema.definitions.Worker.const;
const reply=compileJsonSchemaSubset({$ref:"#/definitions/Plan",definitions:schema.definitions});
const failure="Invalid native TypeScript unit plan / Ungültiger nativer TypeScript-Einheitenplan";

/** 🗜️ Encodes resolved paths once while keeping the compiler's exact edge membership. */
export function packTypeScriptUnitInputsV1(imports:TypeScriptImportsV1){
  const ids=new Map(imports.files.map((file,index)=>[file,index])),jsonIds=new Map<string,number>(),jsonFiles:string[]=[];
  const edges:[number,number][]=[],json:[number,number][]=[];
  for(const [from,to] of imports.edges){
    const a=ids.get(from),b=ids.get(to);
    if(a!==undefined&&b!==undefined)edges.push([a,b]);
  }
  for(const [from,to] of imports.json){
    const a=ids.get(from);if(a===undefined)continue;
    let b=jsonIds.get(to);
    if(b===undefined){b=jsonFiles.length;jsonIds.set(to,b);jsonFiles.push(to);}
    json.push([a,b]);
  }
  return {files:imports.files,manifests:imports.manifests,edges,jsonFiles,json};
}

/** 🔏️ Projects the exact resolved input of the existing compiler owner while its Original remains held. */
export async function nativeTypeScriptUnitPlanV1(imports:TypeScriptImportsV1,policy:TypeScriptUnitsDocumentV1,family:string,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<TypeScriptUnitPlanV1|undefined> {
  requireIssuedResourceControlInvocationV1(control,invocation);
  const executable=process.env[worker.environment];
  if(!executable||!isAbsolute(executable))return undefined;
  const authority=readNativeCallerAuthorityV1(invocation.capabilities),workspace=authority.repositoryRoot;
  try {if(registeredToolExecutableV1("repo",workspace)!==executable)return undefined;}
  catch(error){if((error as {code?:string}).code==="tool-missing")return undefined;throw error;}
  const maximumOutputBytes=Math.min(worker.maximumBytes,authority.transport.maximumBytes);

  if(family.length>schema.definitions.File.maxLength || imports.files.length>schema.properties.files.maxItems || imports.manifests.length>schema.properties.manifests.maxItems || imports.edges.length>schema.properties.edges.maxItems || imports.json.length>schema.properties.json.maxItems)return undefined;
  const overlong=(path:string)=>path.length>schema.definitions.File.maxLength;
  if(imports.files.some(overlong)||imports.manifests.some(overlong)||imports.edges.some(edge=>edge.some(overlong))||imports.json.some(edge=>edge.some(overlong)))return undefined;
  checkResourceLeaseControl(control);
  const input=packTypeScriptUnitInputsV1(imports);
  if(input.jsonFiles.length>schema.properties.jsonFiles.maxItems)return undefined;
  const bytes=Buffer.from(JSON.stringify({version:1,family,policy,maximumOutputBytes,...input}));
  if(bytes.length>worker.maximumBytes)return undefined;
  checkResourceLeaseControl(control);
  const phase="typecheck.units.native-plan";
  const result=await profilePhaseV1(phase,()=>captureOwnedCommandResultV1(executable,[worker.argument],workspace,{
    control,env:{},input:{version:1,base64:bytes.toString("base64")},output:{maximumBytes:maximumOutputBytes,maximumLines:1},
  }));
  checkResourceLeaseControl(control);
  if(result.status===worker.unavailable&&result.signal===null&&!result.stdout&&!result.stderr)return undefined;
  if(result.status!==0||result.signal!==null||result.stderr)throw Error(failure);
  const plan=JSON.parse(result.stdout) as TypeScriptUnitPlanV1;
  if(reply.validate(plan).length||plan.family!==family)throw Error(failure);
  const {digest,...body}=plan;
  if(createHash("sha256").update(JSON.stringify(body)).update("\0").digest("hex")!==digest)throw Error(failure);
  profileMarkV1(phase+".served");
  return plan;
}
