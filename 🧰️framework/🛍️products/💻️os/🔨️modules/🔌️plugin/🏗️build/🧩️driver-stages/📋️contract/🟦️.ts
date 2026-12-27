import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
export type ComponentStageFacetV1="model"|"browser";

/** 🧰️ Reads the explicit component manifest, optional emitter pin and optional fresh Cargo lane. */
export function componentInvocationArgumentsV1(args: readonly string[]): Readonly<{manifest:string;publishedEmitter?:string;freshLane:boolean;facet:ComponentStageFacetV1}> {
 const usage="component --manifest <Cargo.toml> [--published-emitter <binarySha256:receiptSha256:indexSha256>] [--facet <model|browser>] [--fresh-lane]";
 const manifest=args[1];if(args[0]!=="--manifest"||!manifest||manifest.startsWith("--"))throw Error(usage);
 let index=2,publishedEmitter:string|undefined,facet:ComponentStageFacetV1="browser";
 if(args[index]==="--published-emitter"){publishedEmitter=args[index+1];if(!publishedEmitter||publishedEmitter.startsWith("--"))throw Error(usage);index+=2;}
 if(args[index]==="--facet"){const value=args[index+1];if(value!=="model"&&value!=="browser")throw Error(usage);facet=value;index+=2;}
 const freshLane=args[index]==="--fresh-lane";if(freshLane)index++;
 if(index!==args.length)throw Error(usage);
 return {manifest,...(publishedEmitter===undefined?{}:{publishedEmitter}),freshLane,facet};
}

/** 🧩️ Reads the workspace manifest and the plugin ids of one release pass: `pass --workspace <Cargo.toml> --component <id> [--component <id>…]`, every id once. */
export function componentPassInvocationArgumentsV1(args: readonly string[]): Readonly<{workspace:string;components:readonly string[]}> {
 const usage="pass --workspace <Cargo.toml> --component <plugin-id> [--component <plugin-id>…]",id=/^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$/u;
 const workspace=args[1];if(args[0]!=="--workspace"||!workspace||workspace.startsWith("--"))throw Error(usage);
 const components:string[]=[];
 for(let index=2;index<args.length;index+=2){const value=args[index+1];if(args[index]!=="--component"||value===undefined||!id.test(value)||components.includes(value))throw Error(usage);components.push(value);}
 if(!components.length)throw Error(usage);
 return Object.freeze({workspace,components:Object.freeze(components)});
}

/** 🪜️ Copies the closed component delivery facet into the exact finite stage dependency graph. */
export function componentStagePlanV1(value:unknown,deployable:boolean):readonly Readonly<{name:string;after:readonly string[]}>[]{
 if(validateJsonSchemaSubset(schema,value).length||typeof deployable!=="boolean")throw Error("Closed model/browser stage facet required");
 const browser=(value as{facet:ComponentStageFacetV1}).facet==="browser"&&deployable,rows=browser?[{name:"describe",after:[]},{name:"model",after:["describe"]},{name:"transpile",after:[]},{name:"optimize",after:["transpile","model"]},{name:"browser",after:["model","optimize"]},{name:"complete",after:["model","browser"]},{name:"discard",after:["complete"]}]:[{name:"describe",after:[]},{name:"model",after:["describe"]},{name:"complete",after:["model"]},{name:"discard",after:["complete"]}];
 return Object.freeze(rows.map(row=>Object.freeze({...row,after:Object.freeze(row.after)})));
}

/** 🌐️ Publishes browser support before owner preparation and compilation of a describe selection. */
export async function runComponentDescribeV1<T>(value:unknown,ports:Readonly<{support:()=>Promise<void>;prepare?:()=>Promise<void>;build:()=>Promise<T>}>):Promise<T>{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed model/browser stage facet required");
 if((value as {facet:ComponentStageFacetV1}).facet==="browser")await ports.support();
 if(ports.prepare)await ports.prepare();
 return ports.build();
}
