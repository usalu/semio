import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{readBuildMode,type BuildMode}from"../🟦️.ts";
import sourceSchema from"./🧬️schema/🔣️.json"with{type:"json"};
const schema:typeof sourceSchema=JSON.parse(JSON.stringify(sourceSchema)),protocol=Object.freeze({...schema.definitions.Protocol.const});
const refuse=(name:string,german:string,observed:number,bound:number):void=>{if(observed>bound)throw Error("Cargo profile "+name+" "+observed+" exceed the bound "+bound+". / Cargo-Profil-"+german+" "+observed+" überschreiten die Grenze "+bound+".");};
/** 📥️ Inserts finite mode-matched inline selectors into Cargo's receiver before opaque program arguments; DATA issues no authority. The invocation bound is the declared arguments plus one `--config=<selector>` argument per selector. */
export function appendCargoProfileConfigurationArgumentsV1(args:readonly string[],mode:BuildMode,selectors:readonly string[]):readonly string[]{
 mode=readBuildMode(mode);
 if(Array.isArray(args))refuse("declared arguments","deklarierte Argumente",args.length,protocol.maximumDeclaredArguments);
 if(Array.isArray(selectors))refuse("selectors","Selektoren",selectors.length,protocol.maximumSelectors);
 if(Array.isArray(args)&&Array.isArray(selectors))refuse("bytes per argument","Bytes je Argument",Math.max(0,...[...args,...selectors].map(value=>typeof value==="string"?Buffer.byteLength(value):0)),protocol.maximumArgumentBytes);
 if(validateJsonSchemaSubset(schema.definitions.Arguments,args,schema).length||validateJsonSchemaSubset(schema.definitions.Selectors,selectors,schema).length||selectors.some(value=>!value.startsWith("profile."+mode+".")))throw refuseProcessV1("invalid","build.exact-finite-cargo-profile-selector-data-required");
 const end=args.indexOf("--"),result=[...(end<0?args:args.slice(0,end)),...selectors.map(value=>"--config="+value),...(end<0?[]:args.slice(end))];
 refuse("bytes per argument","Bytes je Argument",Math.max(0,...result.map(value=>Buffer.byteLength(value))),protocol.maximumArgumentBytes);
 refuse("invocation arguments","Aufrufargumente",result.length,protocol.maximumInvocationArguments);refuse("serialized bytes","serialisierte Bytes",Buffer.byteLength(JSON.stringify(result)),protocol.maximumSerializedBytes);
 if(validateJsonSchemaSubset(schema.definitions.Invocation,result,schema).length||result.some(value=>value.includes("\0")))throw refuseProcessV1("invalid","build.exact-finite-cargo-profile-selector-data-required");
 return Object.freeze(result);
}
