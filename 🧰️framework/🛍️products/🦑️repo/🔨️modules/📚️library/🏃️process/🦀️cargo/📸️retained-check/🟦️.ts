import {isAbsolute,join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type RetainedCargoCheckRequestV1=Readonly<{version:1;root:string;digest:string;manifest:string;profile:"release"}>;

/** 📥️ Reads the closed selection before acquiring any compiler resources. */
export function readRetainedCargoCheckRequestV1(value:unknown):RetainedCargoCheckRequestV1{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed retained Cargo check required");
 const row=value as RetainedCargoCheckRequestV1;
 if(!isAbsolute(row.root)||resolve(row.root)!==row.root||row.manifest.split("/").some(part=>part==="."||part===".."||part.endsWith(".")||part.endsWith(" ")))throw Error("Canonical retained Cargo check paths required");
 return Object.freeze({...row});
}

/** 📍 Selects Cargo arguments only for the exact held generation and physical manifest. */
export function retainedCargoCheckSelectionV1(request:RetainedCargoCheckRequestV1,held:Readonly<{root:string;digest:string}>,physicalManifest:string){
 const manifest=join(request.root,request.manifest);
 if(held.root!==request.root||held.digest!==request.digest||physicalManifest!==manifest)throw Error("Exact held Cargo check source and manifest required");
 return Object.freeze({cwd:held.root,manifest,arguments:Object.freeze(["check","--locked","--release","--keep-going","--lib","--bins","--message-format=json-render-diagnostics","--manifest-path",manifest])});
}

/** 🔒️ Requires the admitted invocation to retain the selected locked release check and physical source. */
export function requireRetainedCargoCheckInvocationV1(args:readonly string[],selection:ReturnType<typeof retainedCargoCheckSelectionV1>,manifest:string,physicalManifest:string,compilerConfiguration:string):void{
 const boundary=args.indexOf("--"),head=args.slice(0,boundary<0?args.length:boundary);let profiles=0,release=false;
 for(let index=0;index<head.length;index++){const arg=head[index]!;if(arg==="--release"){profiles++;release=true;}else if(arg==="--profile"){profiles++;release=head[++index]==="release";}else if(arg.startsWith("--profile=")){profiles++;release=arg==="--profile=release";}}
 if(head[0]!=="check"||!head.includes("--locked")||!head.includes("--lib")||!head.includes("--bins")||head.filter(arg=>arg==="--message-format=json-render-diagnostics").length!==1||head.some(arg=>arg==="--message-format"||arg.startsWith("--message-format=")&&arg!=="--message-format=json-render-diagnostics")||profiles!==1||!release||manifest!==selection.manifest||physicalManifest!==selection.manifest||compilerConfiguration!==join(selection.cwd,".cargo/config.toml"))throw Error("Exact locked Cargo check and retained compiler configuration required");
}
