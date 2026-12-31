import { dirname, join } from "node:path";
import { readCatalogFile } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/📥️artifact-io/🟦️.ts";
import { CATALOG_DESCRIPTOR_MAX_BYTES, CATALOG_DESCRIPTOR_PACK_FILENAME } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { candidateReadinessV1, type IfcEditionV1, type ProbeStatusV1 } from "./ifc-two-human-preflight";
import { repositoryCachePartitionRootV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { componentModelLayoutV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts";
import { readComponentModelHeadFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🧭️head/🟦️.ts";
import { pinnedChannelVersion } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🟦️.ts";

const selections={stdio:{pluginId:"stdio",cratePath:"🌎️hub/🧩️compositions/🗄️stdio/🧩️component/📦️packages/🦀️rust",descriptor:"🌎️hub/🧩️compositions/🗄️stdio/🧩️component/🔣️.json"},bim:{pluginId:"stdio-bim",cratePath:"🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component/📦️packages/🦀️rust",descriptor:"🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component/🔣️.json"}} as const;
const ownedRun="20261229T235148361Z-51331-fm5t5v",ownedGrant="a0f1925abaeb07dc820663e02e266e00";

/** 📋 Reads bounded repo-owned observations; it cannot establish held actor authority. */
export async function collectIfcReadinessV1(edition:IfcEditionV1) {
 const root=process.cwd(),products=repositoryCachePartitionRootV1(root,"products");
 let pin:number|undefined;try{pin=pinnedChannelVersion(root);}catch{}
 const component=async (which:keyof typeof selections)=>{
  const row=selections[which];let head:ProbeStatusV1="unavailable",channel:ProbeStatusV1="unavailable",pair:ProbeStatusV1="unavailable",generation:string|undefined,observed:number|undefined,semanticSha256:string|undefined,pairReason:string|undefined;
  try {const layout=componentModelLayoutV1(products,{version:1,mode:"release",pluginId:row.pluginId,cratePath:row.cratePath}),value=await readComponentModelHeadFileV1(layout.head);head=value?"present-unverified":"missing";generation=value?.generation;}catch{}
  let json:Uint8Array|undefined;
  try {json=readCatalogFile(join(root,row.descriptor),root,CATALOG_DESCRIPTOR_MAX_BYTES);const x=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(json));observed=x?.executionProtocol?.appChannelVersion;if(Number.isSafeInteger(observed)&&pin!==undefined)channel=observed===pin?"present-unverified":"mismatch";}catch{}
  try {const pack=readCatalogFile(join(root,dirname(row.descriptor),CATALOG_DESCRIPTOR_PACK_FILENAME),root,CATALOG_DESCRIPTOR_MAX_BYTES);if(!json)throw Error("json unavailable");const parsed=verifySemanticDescriptorPairBytesV1(json,pack);if(parsed.pluginId!==row.pluginId||parsed.packageId!=="semio:"+row.pluginId)throw Error("component identity");pair="present-unverified";semanticSha256=parsed.semanticSha256;}catch(error){pair=(error as NodeJS.ErrnoException).code==="ENOENT"?"missing":"mismatch";const message=String(error);pairReason=pair==="missing"?"file-missing":message.includes("appChannelVersion is unsupported")?"unsupported-channel":message.includes("JSON and pack forms disagree")?"json-pack-disagree":"pair-refused";}
  return {head,channel,pair,pairReason,generation,observed,semanticSha256};
 };
 const repo=async(args:string[])=>{
  const child=Bun.spawn(["repo",...args],{stdout:"pipe",stderr:"pipe",stdin:"ignore",signal:AbortSignal.timeout(10_000)});
  const [out,err,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
  if(code!==0||out.length>4_000_000)throw Error("repo observation unavailable");
  return JSON.parse(out);
 };
 const [stdio,bim]=await Promise.all([component("stdio"),component("bim")]);
 let run:ProbeStatusV1="unavailable",grant:ProbeStatusV1="unavailable",runInfo:unknown=null,grantInfo:unknown=null;
 if(edition==="4x3"){
  try {const x=await repo(["run-record","show",ownedRun,"--json"]);if(x.id!==ownedRun)throw Error("run identity");run=x.state==="running"?"pending":x.state==="finished"?"finished-unverified":"unavailable";runInfo={id:x.id,state:x.state,verdict:x.verdict,exitCode:x.exitCode??null};}catch{}
  try {const x=await repo(["capacity","status","--json"]),held=x.grants?.find((g:any)=>g.id===ownedGrant),queued=x.queue?.find((q:any)=>q.label==="unit-growth:"+ownedGrant);grant=queued?"pending":held?"present-unverified":"missing";grantInfo={id:ownedGrant,reservedMegabytes:held?.reservedMegabytes??null,growthNeedMegabytes:queued?.needMegabytes??null};}catch{}
 }
 const report=candidateReadinessV1(edition,{stdioHead:stdio.head,bimHead:bim.head,stdioChannel:stdio.channel,bimChannel:bim.channel,stdioPair:stdio.pair,bimPair:bim.pair,run,grant});
 return {report,observations:{productsRoot:products,pinnedChannel:pin??null,stdio,bim,run:runInfo,grant:grantInfo}};
}

if(import.meta.main){
 const args=process.argv.slice(2),match=args.length===1?/^--edition=(2x3|4|4x3)$/.exec(args[0]!):null;
 if(!match){console.error("usage: repo tools exec --light bun -- <ticket>/ifc-two-human-preflight-cli.ts --edition=2x3|4|4x3");process.exitCode=2;}
 else {console.log(JSON.stringify(await collectIfcReadinessV1(match[1] as IfcEditionV1)));process.exitCode=2;}
}
