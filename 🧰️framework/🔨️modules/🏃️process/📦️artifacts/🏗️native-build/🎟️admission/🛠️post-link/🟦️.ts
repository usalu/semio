import {chmodSync,copyFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {UNIT_CEILING_POLICY_V1,workerClassOfPolicyV1} from "../🏔️ceiling/🟦️.ts";
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🛠️ The post-link tool policy of the admission schema (`PostLinkPolicyV1`).
 * @see ./🧬️schema/🔣️.json */
export const POST_LINK_POLICY_V1=schema.definitions.PostLinkPolicyV1.const;

/** 🧾️ One post-link tool as the schema declares it. */
export type PostLinkToolV1=Readonly<{name:string;crate:string;baseMegabytes:number;megabytesPerInputMegabyte:number}>;

/** 🔎️ The post-link tool whose unit crate is `crate` on the post-link target, or `undefined` for every compile unit. */
export function postLinkToolOfUnitV1(unit:Readonly<{crate:string;target:string}>):PostLinkToolV1|undefined{
 if(unit.target!==POST_LINK_POLICY_V1.target)return undefined;
 const found=Object.entries(POST_LINK_POLICY_V1.tools).find(([,tool])=>tool.crate===unit.crate);
 return found&&{name:found[0],...found[1]};
}

/** 📏️ The size of a post-link unit in the `lines` of the unit ledger: its input in `inputBytesPerLine` steps, so recorded peaks compare per input size. */
export function postLinkLinesV1(inputBytes:number):number{
 return Math.ceil(Math.max(0,inputBytes)/POST_LINK_POLICY_V1.inputBytesPerLine);
}

/** 🧊️ The cold grant of a post-link tool in megabytes: its declared base plus its scaling with the input size, never above the post-link budget of the worker class. */
export function postLinkColdMegabytesV1(tool:PostLinkToolV1,inputBytes:number,policy=UNIT_CEILING_POLICY_V1):number{
 const budget=workerClassOfPolicyV1(policy).postLinkMegabytes;
 return Math.min(budget,Math.ceil(tool.baseMegabytes+tool.megabytesPerInputMegabyte*Math.max(0,inputBytes)/1048576));
}

/** 🧮️ The exact cold bytes of a post-link tool on a `renderer-wgpu` input: its declared base plus its scaling with the input, bounded by the input size the forecast family declares, never capped by the worker class so the forecast stays an independent oracle input.
 * @see ./🧬️schema/🔣️.json (`PostLinkPolicyV1.forecastFamilies`) */
export function postLinkRendererColdBytesV1(name:keyof typeof POST_LINK_POLICY_V1.tools,inputBytes:number):number{
 const family=POST_LINK_POLICY_V1.forecastFamilies["renderer-wgpu"],tool=POST_LINK_POLICY_V1.tools[name];
 if(tool===undefined)throw refuseNativeBuildV1("invalid","admission.unknown-post-link-tool",{name:String(name)});
 if(!Number.isInteger(inputBytes)||inputBytes<0||inputBytes>family.maximumInputBytes)throw refuseNativeBuildV1("invalid","admission.post-link-input-beyond-forecast",{bytes:String(inputBytes),maximum:String(family.maximumInputBytes),family:"renderer-wgpu"});
 return tool.baseMegabytes*1048576+tool.megabytesPerInputMegabyte*inputBytes;
}

/** 🔗️ The environment variable that carries the real executable of a post-link tool to its scheduler copy. */
export function postLinkToolVariableV1(name:string):string{
 return`SEMIO_POST_LINK_${name.toUpperCase().replaceAll("-","_")}`;
}

/** 🪞️ Puts a copy of the `scheduler` named like each post-link tool in `directory` so a tool that spawns its siblings by name (`wasm-pack` runs `wasm-bindgen` and `wasm-opt` from `PATH`) reaches the admission wrapper first. Returns the environment that puts `directory` first on `PATH` and makes each copy run its real executable from `tools`. */
export function postLinkShimEnvironmentV1(directory:string,scheduler:string,tools:Readonly<Record<string,string>>,environment:Readonly<Record<string,string|undefined>>,windows:boolean=process.platform==="win32"):Record<string,string>{
 mkdirSync(directory,{recursive:true});
 const out:Record<string,string>={},key=Object.keys(environment).find(name=>name.toUpperCase()==="PATH")??"PATH";
 for(const [name,real] of Object.entries(tools)){
  if(!(name in POST_LINK_POLICY_V1.tools))throw refuseNativeBuildV1("invalid","admission.unknown-post-link-tool",{name:String(name)});
  const copy=join(directory,windows?`${name}.exe`:name);
  copyFileSync(scheduler,copy);
  chmodSync(copy,0o755);
  out[postLinkToolVariableV1(name)]=real;
 }
 out[key]=[directory,environment[key]].filter(Boolean).join(windows?";":":");
 return out;
}
