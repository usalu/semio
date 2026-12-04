import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
export type ComponentStageFacetV1="model"|"browser";

/** 🧰️ Reads the explicit component manifest, optional emitter pin and optional fresh Cargo lane. */
export function componentInvocationArgumentsV1(args: readonly string[]): Readonly<{manifest:string;publishedEmitter?:string;freshLane:boolean}> {
 const freshLane=args.at(-1)==="--fresh-lane",count=args.length-Number(freshLane),manifest=args[1];
 if(args[0]!=="--manifest"||!manifest||!(count===2||count===4&&args[2]==="--published-emitter"))
  throw Error("component --manifest <Cargo.toml> [--published-emitter <binarySha256:receiptSha256:indexSha256>] [--fresh-lane]");
 return {manifest,...(count===4?{publishedEmitter:args[3]!}:{}),freshLane};
}

/** 🪜️ Copies the closed component delivery facet into the exact finite stage dependency graph. */
export function componentStagePlanV1(value:unknown,deployable:boolean):readonly Readonly<{name:string;after:readonly string[]}>[]{
 if(validateJsonSchemaSubset(schema,value).length||typeof deployable!=="boolean")throw Error("Closed model/browser stage facet required");
 const browser=(value as{facet:ComponentStageFacetV1}).facet==="browser"&&deployable,rows=browser?[{name:"describe",after:[]},{name:"model",after:["describe"]},{name:"transpile",after:[]},{name:"optimize",after:["transpile","model"]},{name:"browser",after:["model","optimize"]},{name:"complete",after:["model","browser"]},{name:"discard",after:["complete"]}]:[{name:"describe",after:[]},{name:"model",after:["describe"]},{name:"complete",after:["model"]},{name:"discard",after:["complete"]}];
 return Object.freeze(rows.map(row=>Object.freeze({...row,after:Object.freeze(row.after)})));
}

/** 🌐️ Publishes browser support before owner preparation and compilation of a describe selection. */
export async function runComponentDescribeV1<T>(value:unknown,ports:Readonly<{support:()=>Promise<void>;prepare:()=>Promise<void>;build:()=>Promise<T>}>):Promise<T>{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed model/browser stage facet required");
 if((value as {facet:ComponentStageFacetV1}).facet==="browser")await ports.support();
 await ports.prepare();
 return ports.build();
}
