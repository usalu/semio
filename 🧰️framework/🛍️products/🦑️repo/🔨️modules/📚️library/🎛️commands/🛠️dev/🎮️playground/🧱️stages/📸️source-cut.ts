import {isAbsolute,resolve} from "node:path";

/** 🔏️ Admits only the exact issued model and a physically held managed source. */
export async function admitHeldModelSourceV1(input:Readonly<{workspace:string;argv:readonly string[];pluginIds:ReadonlySet<string>;mode:string;facet:string;sourceCut:Readonly<{root:string;sha256:string}>}>,hold:(root:string,origin:string)=>Promise<Readonly<{root:string;origin:string;digest:string}>>):Promise<Readonly<{root:string;origin:string;digest:string}>>{
 const ids=[...input.pluginIds],cut=input.sourceCut;
 if(ids.length!==1||input.mode!=="prototype"||input.facet!=="model"||!isAbsolute(cut.root)||resolve(cut.root)!==cut.root||!/^[a-f0-9]{64}$/u.test(cut.sha256)||JSON.stringify(input.argv)!==JSON.stringify(["dev","mcp","build","os","--model",ids[0],"--source-digest",cut.sha256]))throw Error("Exact issued held MCP model required");
 const source=await hold(cut.root,input.workspace);
 if(source.root!==cut.root||source.origin!==resolve(input.workspace)||source.digest!==cut.sha256)throw Error("Exact held MCP model source required");
 return source;
}
