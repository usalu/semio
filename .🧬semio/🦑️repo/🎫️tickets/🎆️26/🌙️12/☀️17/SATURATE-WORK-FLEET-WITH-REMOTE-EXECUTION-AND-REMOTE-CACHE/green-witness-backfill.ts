import {readFileSync} from "node:fs";
import {join} from "node:path";
import {greenReceiptsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {GREEN_CONTRACTS_V1,greenContractDigestV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {greenContractCompatibleV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🤝️compatible/🟦️.ts";
import {greenWitnessesWriteV1,type GreenWitnessV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🧾️witness/🟦️.ts";

const [binaryPath,receiptSha,triple="darwin-arm64"]=process.argv.slice(2),store=process.env.SEMIO_FLEET_STORE_ROOT!,root=process.cwd();
const binary=readFileSync(binaryPath),text=binary.toString("latin1");
const receipt=greenReceiptsV1(store,triple).find(row=>row.binary.sha256.startsWith(receiptSha))!;
const found:GreenWitnessV1[]=[];
function end(source:string,start:number):number{let depth=0,inside=false;for(let at=start;at<source.length;at++){const c=source[at]!;if(inside){if(c==="\\")at++;else if(c==='"')inside=false;}else if(c==='"')inside=true;else if(c==="{")depth++;else if(c==="}"&&--depth===0)return at+1;}return -1;}
for(const entry of GREEN_CONTRACTS_V1){
 const want=receipt.contracts[entry.path]!;
 const live=readFileSync(join(root,...entry.path.split("/")),"utf8");
 const id=/"\$id":\s*"([^"]+)"/u.exec(live)?.[1];
 const markers=[...id!==undefined?[`"$id": "${id}"`,`"$id":"${id}"`]:[],Buffer.from(live.slice(0,Math.min(80,live.indexOf("\n",3)+30)),"utf8").toString("latin1")];
 let ok=false;
 for(const marker of markers)for(let from=text.indexOf(marker);from>=0&&!ok;from=text.indexOf(marker,from+1)){
  for(let back=from;back>=Math.max(0,from-2000)&&!ok;back--){
   if(text[back]!=="{")continue;
   const stop=end(text,back);if(stop<0)continue;
   const candidate=Buffer.from(text.slice(back,stop),"latin1").toString("utf8");
   if(greenContractDigestV1(entry.kind,candidate)===want){found.push({path:entry.path,digest:want,text:candidate});ok=true;}
  }
 }
 console.log(ok?"found":"missing",entry.path.slice(-60),want.slice(0,8),"live-equal",greenContractDigestV1(entry.kind,live)===want);
}
for(const row of found){const kind=GREEN_CONTRACTS_V1.find(entry=>entry.path===row.path)!.kind;console.log("compatible",kind,row.path.slice(-40),greenContractCompatibleV1(kind,row.text,readFileSync(join(root,...row.path.split("/")),"utf8")));}
if(process.env.WRITE==="1")console.log("written",greenWitnessesWriteV1(store,triple,found));
