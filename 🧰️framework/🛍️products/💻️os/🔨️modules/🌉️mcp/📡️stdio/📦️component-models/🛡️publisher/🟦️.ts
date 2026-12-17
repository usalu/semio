import {createHash} from "node:crypto";
import {lstat,readFile,realpath} from "node:fs/promises";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {readNativeCatalogV1} from "../../../../🔌️plugin/📇️registry/📥️runtime/🟦️.ts";
import {parseDeployedRegistryEntryV1} from "../../../../🔌️plugin/📇️registry/🔎️discovery/🧬️schema/🟦️.ts";
import {TAXONOMY} from "../../../../🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import {catalogReceiptCurrentV1} from "../../../../🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import {parseCatalogPublicationV1,publicationIncludesPackageV1} from "../../../../🔌️plugin/📇️registry/📣️publication/🟦️.ts";
import {registryCatalogInputView} from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import {mcpComponentProjectV1} from "../🚀️child/🟦️.ts";

type Missing=Readonly<{pluginId:string;cratePath:string}>;
type Snapshot=Readonly<{root:string;catalogRoot:string;digest:string}>;
const names=["📣️publication.json","🦀️catalog.json","🔌️plugins.json","🧾️receipt.json"] as const;
async function read(path:string,signal:AbortSignal):Promise<string>{signal.throwIfAborted();const facts=await lstat(path);if(!facts.isFile()||facts.isSymbolicLink()||facts.nlink!==1||facts.size>8388608)throw Error("Bounded regular catalog publication file required");const bytes=await readFile(path,{signal});if(bytes.length!==facts.size)throw Error("Catalog publication changed while reading");return new TextDecoder("utf-8",{fatal:true}).decode(bytes);}
/** 🔏️ Observes the selected current publisher and validates its exact missing component row. */
export async function inspectMcpPublisherV1(workspace:string,catalogRoot:string|undefined,missing:Missing,signal:AbortSignal,expected?:Snapshot):Promise<Snapshot>{
 signal.throwIfAborted();if(!catalogRoot)throw Error("Selected catalog publisher required");
 const root=await realpath(workspace),catalog=await realpath(catalogRoot);if(root!==resolve(workspace)||catalog!==resolve(catalogRoot))throw Error("Canonical selected catalog path required");
 const texts=await Promise.all(names.map(name=>read(join(catalog,name),signal))),digest=createHash("sha256").update(texts.map((text,index)=>names[index]+"\0"+text).join("\0")).digest("hex");
 const publication=parseCatalogPublicationV1(JSON.parse(texts[0]!));if(resolve(root,publication.outputRoot)!==catalog)throw Error("Selected catalog publisher output changed");
 const native=readNativeCatalogV1(JSON.parse(texts[1]!)),parsed:unknown=JSON.parse(texts[2]!);if(!Array.isArray(parsed)||parsed.length>100000)throw Error("Bounded published plugin registry required");
 const rows=parsed.map(parseDeployedRegistryEntryV1),ids=new Set<string>();for(const row of rows){if(ids.has(row.pluginId))throw Error("Ambiguous published plugin identity");ids.add(row.pluginId)}
 const matches=native.plugins.filter(row=>row.pluginId===missing.pluginId),publishers=rows.filter(row=>row.pluginId===missing.pluginId);if(matches.length!==1||publishers.length!==1||native.plugins.filter(row=>row.cratePath===missing.cratePath).length!==1||rows.filter(row=>row.cratePath===missing.cratePath).length!==1||matches[0]!.cratePath!==missing.cratePath||publishers[0]!.cratePath!==missing.cratePath||publishers[0]!.wasmOut!==matches[0]!.wasmOut||publishers[0]!.role!==matches[0]!.role)throw Error("Missing component differs from selected catalog publisher");
 const crate=missing.cratePath;if(isAbsolute(crate)||crate.includes("\\")||crate.split("/").some(part=>!part||part==="."||part==="..")||!publicationIncludesPackageV1(publication,crate+"/Cargo.toml"))throw Error("Catalog publisher does not own component package");
 const manifest=resolve(root,crate,"Cargo.toml"),local=relative(root,manifest);if(!local||local===".."||local.startsWith(".."+sep)||await realpath(manifest)!==manifest)throw Error("Canonical publisher Cargo manifest required");
 if(mcpComponentProjectV1(root,crate)!==publishers[0]!.packageName)throw Error("Cargo package differs from selected publisher");
 signal.throwIfAborted();if(!catalogReceiptCurrentV1(root,catalog,registryCatalogInputView(root,TAXONOMY)))throw Error("Current selected catalog receipt required");signal.throwIfAborted();const after=await Promise.all(names.map(name=>read(join(catalog,name),signal)));if(after.some((text,index)=>text!==texts[index]))throw Error("Selected catalog changed during receipt validation");
 const snapshot=Object.freeze({root,catalogRoot:catalog,digest});if(expected&&(expected.root!==root||expected.catalogRoot!==catalog||expected.digest!==digest))throw Error("Selected catalog generation changed");return snapshot;
}
