import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readdirSync} from "node:fs";
import {homedir} from "node:os";
import {resolve} from "node:path";

const cut="c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0";
const checkout=resolve(import.meta.dirname,"../../../../../../..");
const source=resolve(homedir(),".lv/o/3f08/c",cut.slice(0,12));
const retained=process.argv.includes("--retained-envelope");
const restored=process.argv.includes("--restored-custody");
if(retained&&restored)throw Error("One Rust envelope custody required");
const store=resolve(checkout,".cache/b",retained?"birth-4acf58f48a8e4a03b4accc09":"r");
const root=resolve(store,"m/u");
const owner=resolve(import.meta.dirname,"🗑️generated/hub-held-c121-dec17-owner");
const id="qc2bbd7";
const read=(path:string)=>readFileSync(path,"utf8");
let expectedDevice=16777259;
if(restored){
 const proof=JSON.parse(read(resolve(import.meta.dirname,"🗑️generated/rust-restored-custody-dec17.json")));
 const envelope=lstatSync(store),backing=lstatSync(resolve(store,"fixed.dmg")),mount=lstatSync(resolve(store,"m"));
 const identity=JSON.stringify([[envelope.dev,envelope.ino],[backing.dev,backing.ino,backing.size],[mount.dev,mount.ino]]);
 const receipt=createHash("sha256").update(read(resolve(store,"image.json"))).digest("hex");
 if(proof.version!==1||!envelope.isDirectory()||!mount.isDirectory()||!backing.isFile()||backing.nlink!==1
  ||identity!==JSON.stringify([proof.envelope,proof.backing,proof.mount])||receipt!==proof.receiptSha256
  ||JSON.stringify(proof.lane)!==JSON.stringify([mount.dev,2540922]))throw Error("Published Rust custody changed");
 expectedDevice=mount.dev;
}
if(retained){
 const receipt=createHash("sha256").update(read(resolve(store,"image.json"))).digest("hex");
 const backing=lstatSync(resolve(store,"fixed.dmg")),mount=lstatSync(resolve(store,"m"));
 if(receipt!=="9444d6889ea4b7ce9ec9f4e8f23b6d20dd162a27532c9fe7c8edf9a17a37284e"
  || !backing.isFile() || backing.dev!==16777233 || backing.ino!==393100233 || backing.size!==20400087040
  || !mount.isDirectory() || mount.dev!==16777259 || mount.ino!==2)
  throw Error("Retained Rust envelope identity changed");
}
const rows=createHash("sha256").update(readFileSync(resolve(source,".snapshot.rows"))).digest("hex");
if (JSON.parse(read(resolve(source,".snapshot.json"))).digest!==cut || rows!==cut
 || read(resolve(owner,"owner.pid")).trim()!=="22805" || read(resolve(owner,"owner.exit")).trim()!=="143")
 throw Error("Closed retained owner identity changed");
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const {lanePathsV1,laneLiveV1,readLaneV1,holdLaneV1}=await import(resolve(source,library,"⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts"));
const lane=lanePathsV1(root,id),facts=lstatSync(lane.base),now=Date.now();
if (!facts.isDirectory() || facts.dev!==expectedDevice || facts.ino!==2540922
 || JSON.parse(read(resolve(lane.base,"product.json"))).key!=="c2bbd7f46d435880fd254c50a7b866877fe0d331c03551b094a5c1bb4955c0f3"
 || readdirSync(lane.live).length!==0 || laneLiveV1(lane,now) || !readLaneV1(root,id)?.holdUntilMs)
 throw Error("Retained warm lane custody changed");
if(!holdLaneV1(root,id,now))throw Error("Warm lane hold renewal refused");
console.log(JSON.stringify({id,device:facts.dev,inode:facts.ino,retained,restored,holdUntil:new Date(readLaneV1(root,id)?.holdUntilMs).toISOString()}));
