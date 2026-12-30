import {createHash} from "node:crypto";
import {lstat,readFile,readdir} from "node:fs/promises";
import {join} from "node:path";
import {admitTranspileReceiptV1,selectedTranspileCoresV1} from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";

type Row=Readonly<{path:string;bytes:number;sha256:string;start?:boolean;content?:Readonly<{bytes:number;sha256:string}>}>;
const directory="🔌️plugin-modules/🖍️draw/",base="semio_hub_draw_component";
const sha=(value:Uint8Array|string)=>createHash("sha256").update(value).digest("hex");

/** 🧭️ Selects the attested Draw factory and core set, then checks the exact staged release rows. */
export async function drawStartRosterV1(viteOutput:string,signal?:AbortSignal):Promise<Readonly<{start:readonly string[];coreContent:readonly Readonly<{path:string;bytes:number;sha256:string}>[];verify(release:Readonly<{files:readonly Row[]}>):void}>>{
 const root=join(viteOutput,directory);signal?.throwIfAborted();
 const read=async(name:string)=>{signal?.throwIfAborted();const path=join(root,name),info=await lstat(path);if(!info.isFile()||info.isSymbolicLink()||info.size>16*1024*1024)throw Error("Invalid Draw startup evidence: "+name);return readFile(path,{signal});};
 const componentBytes=await read("🧾️receipt.json"),component=JSON.parse(componentBytes.toString("utf8"));
 const proof=admitTranspileReceiptV1(JSON.parse((await read("🧾️transpile.json")).toString("utf8")));
 if(component.schema!=="semio.plugin.component-receipt/v1"||component.pluginId!=="draw"||component.packageId!=="semio:draw"||component.profile!=="release"||proof.profile!=="release"||proof.componentReceiptSha256!==sha(componentBytes)||proof.rawComponentSha256!==component.wasmSha256||proof.transpile.key.tools.base!==base)throw Error("Draw startup evidence identity differs");
 const selected=selectedTranspileCoresV1(proof);
 if(!selected.some(row=>row.path===base+".core.wasm")||selected.some(row=>!new RegExp("^"+base+"\\.core[0-9]*\\.wasm$").test(row.path)))throw Error("Invalid Draw startup cores");
 const names=await readdir(root),cores=new Map<string,string>();
 for(const row of selected){const matches=[row.path,row.path+".gz.bin"].filter(name=>names.includes(name));if(matches.length!==1)throw Error("Draw startup core coverage differs");const info=await lstat(join(root,matches[0]!));if(!info.isFile()||info.isSymbolicLink())throw Error("Invalid Draw startup core");cores.set(row.path,matches[0]!);}
 const possible=names.filter(name=>name.startsWith(base+".core"));if(possible.length!==cores.size||possible.some(name=>![...cores.values()].includes(name)))throw Error("Extra Draw startup core");
 const bindingName=base+".js",binding=await read(bindingName),text=new TextDecoder("utf-8",{fatal:true}).decode(binding),seen=new Set<string>();
 const pattern=/getCoreModule\((['"])([^'"]+)\1\)/gu;
 const original=text.replace(pattern,(_whole,quote:string,name:string)=>{const entry=[...cores].find(([,actual])=>actual===name);if(!entry)throw Error("Unexpected Draw factory core");seen.add(entry[0]);return "getCoreModule("+quote+entry[0]+quote+")";});
 if(seen.size!==cores.size)throw Error("Missing Draw factory core");
 const row=proof.transpile.files.find(row=>row.path===bindingName);if(!row||row.bytes!==Buffer.byteLength(original)||row.sha256!==sha(original))throw Error("Draw factory differs from transpile evidence");
 const expected=new Map(selected.map(row=>[row.path,row]));
 const emitted=new Map([...cores].map(([raw,actual])=>[raw,actual===raw?raw.replace(/\.wasm$/u,"-"+expected.get(raw)!.sha256.slice(0,16)+".wasm.gz.bin"):actual]));
 const stagedBinding=text.replace(pattern,(_whole,quote:string,name:string)=>{const entry=[...cores].find(([,actual])=>actual===name)!;return "getCoreModule("+quote+emitted.get(entry[0])+quote+")";});
 const start=[directory+bindingName,...[...cores.values()].sort().map(name=>directory+name)];
 const coreContent=selected.map(row=>({path:directory+cores.get(row.path)!,bytes:row.bytes,sha256:row.sha256}));
 return {start,coreContent,verify(release){
  const lookup=(name:string)=>{const rows=release.files.filter(row=>row.path===directory+name);if(rows.length!==1||!rows[0]!.start)throw Error("Draw startup file missing from release");return rows[0]!;};
  const actualBinding=lookup(bindingName);if(actualBinding.bytes!==Buffer.byteLength(stagedBinding)||actualBinding.sha256!==sha(stagedBinding))throw Error("Staged Draw binding differs");
  for(const [raw,name] of emitted){const actual=lookup(name),wanted=expected.get(raw)!;if(actual.content?.bytes!==wanted.bytes||actual.content.sha256!==wanted.sha256)throw Error("Staged Draw core differs");}
  const actual=release.files.filter(row=>row.path.startsWith(directory+base+".core"));if(actual.length!==emitted.size||actual.some(row=>![...emitted.values()].some(name=>row.path===directory+name)))throw Error("Staged Draw core coverage differs");
 }};
}
