import {createHash} from "node:crypto";
import {readFile,stat} from "node:fs/promises";
import {join,resolve} from "node:path";
import {checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import type {DeclarationV1} from "../../../../../../🏗️build/🪢️slots/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";

const cuts=UNIT_CACHE_POLICY_V1.gc.staleness.cuts;

/** ✂️ The authenticated source cut a unit entry was compiled from (`Entry.cut` of the unit cache schema). */
export type UnitCutV1=Readonly<{root:string;digest:string;publishedMs:number}>;

/** 🧾️ One scanned entry as the cut retention sees it: its row key, the cut its newest variant records and what it declared. */
export type UnitCutRowV1=Readonly<{key:string;cut?:UnitCutV1|undefined;declaration:DeclarationV1|undefined}>;

/** 🔏️ Whether a cut is authentic and unexpired: published less than `gc.staleness.cuts.maximumAgeMilliseconds` ago, rooted at the snapshot directory its digest names below the checkout base of the workspace, its receipt (bounded to `maximumReceiptBytes`) names the same digest and the workspace as origin, and the rows file hashes to that digest. */
export async function validUnitCutV1(workspace:string,cut:UnitCutV1,nowMs:number,signal?:AbortSignal):Promise<boolean>{
 try{
  signal?.throwIfAborted();
  const protocol=checkoutSnapshotProtocolV1();
  if(nowMs-cut.publishedMs>=cuts.maximumAgeMilliseconds)return false;
  if(resolve(cut.root)!==join(checkoutSnapshotBaseV1(workspace),cut.digest.slice(0,protocol.idCharacters)))return false;
  const receiptPath=join(cut.root,protocol.receiptName);
  if((await stat(receiptPath)).size>cuts.maximumReceiptBytes)return false;
  const receipt=JSON.parse(await readFile(receiptPath,"utf8")) as {digest?:unknown;origin?:unknown};
  if(receipt.digest!==cut.digest||receipt.origin!==workspace)return false;
  return createHash("sha256").update(await readFile(join(cut.root,protocol.rowsName))).digest("hex")===cut.digest;
 }catch(error){if(signal?.aborted===true)throw error;return false;}
}

/** 🧷️ Chooses what the newest authenticated cuts retain: of the entries that record a valid cut, those of the `gc.staleness.cuts.retained` most recently published distinct cuts whose declared workspace sources all equal the files of that cut. They are roots of the retention judge, and their declaration no longer names workspace sources (the cut vouches for them instead of the moving tree). Pure of the live tree: it reads only the cut directories. */
export async function retainedUnitCutsV1(rows:readonly UnitCutRowV1[],options:Readonly<{workspace:string;nowMs:number;signal?:AbortSignal}>):Promise<Readonly<{roots:ReadonlySet<string>;declarations:ReadonlyMap<string,DeclarationV1>}>>{
 const verdicts=new Map<string,Promise<boolean>>(),valid=(cut:UnitCutV1):Promise<boolean>=>{const id=cut.root+"\n"+cut.digest;let known=verdicts.get(id);if(known===undefined){known=validUnitCutV1(options.workspace,cut,options.nowMs,options.signal);verdicts.set(id,known);}return known;};
 const candidates:{row:UnitCutRowV1;cut:UnitCutV1}[]=[];
 for(const row of rows)if(row.cut!==undefined&&row.declaration!==undefined&&await valid(row.cut))candidates.push({row,cut:row.cut});
 const newest=new Map<string,number>();
 for(const {cut} of candidates)newest.set(cut.digest,Math.max(newest.get(cut.digest)??0,cut.publishedMs));
 const kept=new Set([...newest].sort((left,right)=>right[1]-left[1]||(left[0]<right[0]?-1:1)).slice(0,cuts.retained).map(([digest])=>digest));
 const roots=new Set<string>(),declarations=new Map<string,DeclarationV1>();
 for(const {row,cut} of candidates){
  if(!kept.has(cut.digest))continue;
  const declaration=row.declaration!;let proved=true;
  for(const source of declaration.sources)try{if(createHash("sha256").update(await readFile(join(cut.root,source.path))).digest("hex")!==source.sha256){proved=false;break;}}catch{proved=false;break;}
  if(!proved)continue;
  roots.add(row.key);declarations.set(row.key,Object.freeze({...declaration,sources:[]}));
 }
 return Object.freeze({roots,declarations});
}
