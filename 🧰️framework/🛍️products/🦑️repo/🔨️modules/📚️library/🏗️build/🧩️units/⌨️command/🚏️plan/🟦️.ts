import {isAbsolute} from "node:path";
import {captureOwnedCommandResultV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../⏱️profile/🟨️.mjs";
import type {UnitGraphV1} from "../../🕸️graph/🟦️.ts";
import type {CppProjectV1} from "../../🛠️cpp/🟦️.ts";
import type {GoBuildContextV1} from "../../🐹️go/🟦️.ts";
import type {CanonicalGoLayout} from "../../../../🔍️discovery/🐹️go-layout/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};
import unitSchema from "../../🧬️schema/🔣️.json" with {type:"json"};

const port=schema.definitions.Worker.const;
const failure="Native unit plan failed / Die native Einheitenplanung ist fehlgeschlagen";

export type NativePlanContextV1=Readonly<{language:"wit"}|{language:"tex"|"dotnet"|"python";toolchain:string}|{language:"cpp";project:CppProjectV1}|
 ({language:"go";toolchain:string;context:GoBuildContextV1}&({layout:CanonicalGoLayout;replacements?:never}|{layout?:never;replacements:readonly (readonly [string,string])[]}))>;
export type NativeUnitPlanV1=Readonly<{version:1;graph:UnitGraphV1;units:number;edges:number;layers:number;bazel?:string|null}>;

/** 🪆️ Reads the layout from the same authority as the default Go compiler overlay. */
export async function nativeGoUnitLayoutV1():Promise<CanonicalGoLayout|undefined>{
 if(!process.env[port.goOverlayEnvironment]||process.env[port.goOverlayEnvironment]!==process.env[port.goEnvironment])return undefined;
 const {readCanonicalGoLayoutV1}=await import("../../../../🔍️discovery/🐹️go-layout/🟦️.ts");
 return readCanonicalGoLayoutV1();
}

/** 🧩️ Builds a graph from paths selected by the original inventory owner. */
export async function nativeUnitPlanV1(root:string,files:readonly string[],context:NativePlanContextV1,original:ScriptInvocation,bazelLocale?:"en"|"de"):Promise<NativeUnitPlanV1|undefined>{
 const {language}=context;
 const executable=process.env[language==="tex"?port.texEnvironment:language==="dotnet"?port.dotnetEnvironment:language==="cpp"?port.cppEnvironment:language==="python"?port.pythonEnvironment:language==="go"?port.goEnvironment:port.environment];
 if(!executable||!isAbsolute(executable))return undefined;
 try{if(registeredToolExecutableV1("repo",root)!==executable)return undefined;}
 catch(error){if((error as {code?:string}).code==="tool-missing")return undefined;throw error;}
 if(context.language==="go"&&context.layout&&process.env[port.goOverlayEnvironment]!==executable)return undefined;
 const bazelLanguage=process.env[port.bazelEnvironment]===executable?bazelLocale:undefined;
 const bounds=schema.definitions.Files;
 if(files.length>bounds.maxItems||files.some(path=>path.length>bounds.items.maxLength))return undefined;
 if("toolchain" in context&&(!context.toolchain||context.toolchain.length>schema.definitions.Tex.properties.toolchain.maxLength))return undefined;
 if(context.language==="go"&&(!/^[a-z0-9]+$/.test(context.context.goos)||!/^[a-z0-9]+$/.test(context.context.goarch)||
     context.replacements?.some(pair=>pair.some(path=>!path||path.length>bounds.items.maxLength))))return undefined;
 const bytes=Buffer.from(JSON.stringify({version:1,files,...context,bazelLanguage}));
 if(bytes.length>port.maximumBytes)return undefined;
 const phase=`units.native-${language}-plan`;
 return withIssuedResourceControlV1(original,`units:plan:${language}`,0,async control=>{
  const result=await profilePhaseV1(phase,()=>captureOwnedCommandResultV1(executable,[port.argument],root,{
   control,env:{},input:{version:1,base64:bytes.toString("base64")},output:{maximumBytes:port.maximumBytes,maximumLines:1},
  }));
  checkResourceLeaseControl(control);
  if(result.status===port.unavailable&&result.signal===null&&!result.stdout&&!result.stderr)return undefined;
  if(result.signal!==null||result.status!==0||result.stderr)throw Error(failure);
  const reply=JSON.parse(result.stdout) as NativeUnitPlanV1;
  if(reply.version!==1||Object.keys(reply).length!==(bazelLanguage?6:5)||reply.graph?.version!==1||!Array.isArray(reply.graph.units)||
     (bazelLanguage!==undefined&&reply.bazel!==null&&typeof reply.bazel!=="string")||
     reply.graph.units.length!==reply.units||[reply.units,reply.edges,reply.layers].some(value=>!Number.isSafeInteger(value)||value<0)||reply.layers>reply.units)throw Error(failure);
  profileMarkV1(phase+".served");
  if(context.language==="go"&&context.layout)profileMarkV1("units.native-go-overlay.served");
  if(typeof reply.bazel==="string")profileMarkV1("units.native-bazel-emit.served");
  const keys=Object.keys(unitSchema.definitions.Unit.properties) as (keyof UnitGraphV1["units"][number])[];
  const units=reply.graph.units.map(unit=>{
   if(unit.language==="tex"){
    const {SOURCE_DATE_EPOCH,FORCE_SOURCE_DATE,SEMIO_TEX_STEM}=unit.action.env;
    unit={...unit,action:{argv:unit.action.argv,env:{SOURCE_DATE_EPOCH:SOURCE_DATE_EPOCH!,FORCE_SOURCE_DATE:FORCE_SOURCE_DATE!,SEMIO_TEX_STEM:SEMIO_TEX_STEM!}}};
   }
   if(unit.language==="dotnet"){
    const {DOTNET_CLI_TELEMETRY_OPTOUT,DOTNET_NOLOGO,MSBUILDDISABLENODEREUSE,SEMIO_DOTNET_ASSEMBLY,SEMIO_BAZEL_INPUTS}=unit.action.env;
    unit={...unit,action:{argv:unit.action.argv,env:{DOTNET_CLI_TELEMETRY_OPTOUT:DOTNET_CLI_TELEMETRY_OPTOUT!,DOTNET_NOLOGO:DOTNET_NOLOGO!,MSBUILDDISABLENODEREUSE:MSBUILDDISABLENODEREUSE!,SEMIO_DOTNET_ASSEMBLY:SEMIO_DOTNET_ASSEMBLY!,SEMIO_BAZEL_INPUTS:SEMIO_BAZEL_INPUTS!}}};
   }
   if(unit.language==="python"){
    const {PYTHONPYCACHEPREFIX,SOURCE_DATE_EPOCH,SEMIO_PYTHON_MODULES}=unit.action.env;
    unit={...unit,action:{argv:unit.action.argv,env:{PYTHONPYCACHEPREFIX:PYTHONPYCACHEPREFIX!,SOURCE_DATE_EPOCH:SOURCE_DATE_EPOCH!,SEMIO_PYTHON_MODULES:SEMIO_PYTHON_MODULES!}}};
   }
   if(unit.language==="cpp"){
    const {SEMIO_CPP_PLAN,SEMIO_BAZEL_INPUTS}=unit.action.env;
    unit={...unit,action:{argv:unit.action.argv,env:{SEMIO_CPP_PLAN:SEMIO_CPP_PLAN!,...SEMIO_BAZEL_INPUTS===undefined?{}:{SEMIO_BAZEL_INPUTS}}}};
   }
   if(unit.language==="go"){
    const {CGO_ENABLED,GOARCH,GOFLAGS,GOOS,SEMIO_GO_MODE,SEMIO_BAZEL_INPUTS,SEMIO_GO_IMPORT_PATH,SEMIO_GO_LANG,SEMIO_GO_STD}=unit.action.env;
    const mode=SEMIO_GO_MODE==="compile"?{SEMIO_GO_MODE,SEMIO_GO_IMPORT_PATH:SEMIO_GO_IMPORT_PATH!,SEMIO_GO_LANG:SEMIO_GO_LANG!,SEMIO_GO_STD:SEMIO_GO_STD!}
     :{SEMIO_GO_MODE:SEMIO_GO_MODE!,SEMIO_BAZEL_INPUTS:SEMIO_BAZEL_INPUTS!};
    unit={...unit,action:{argv:unit.action.argv,env:{CGO_ENABLED:CGO_ENABLED!,GOARCH:GOARCH!,GOFLAGS:GOFLAGS!,GOOS:GOOS!,...mode}}};
   }
   return Object.fromEntries(keys.map(key=>[key,unit[key]]));
  }) as unknown as UnitGraphV1["units"];
  return {...reply,graph:{version:1,units}};
 });
}
