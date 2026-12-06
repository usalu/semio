import {mkdir,writeFile,access,rm} from "node:fs/promises";
import {join,resolve} from "node:path";
import {checkoutSnapshotProtocolV1,retireCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const workspace=process.cwd(),state=resolve(process.argv[2]),protocol=checkoutSnapshotProtocolV1(),base=join(state,protocol.directory);
const [held,dead,other,future]=["239ce0437020","12a8e4138d88","c2be99180035","aaaaaaaaaaaa"];
for(const id of [held,dead,other,future])await mkdir(join(base,id),{recursive:true});
await mkdir(join(base,protocol.holdersName,held),{recursive:true});
await writeFile(join(base,protocol.holdersName,held,String(process.pid)),"");
await mkdir(join(base,".t99999999-abandoned"));
if(await retireCheckoutSnapshotV1({workspace,state,id:held}))throw Error("Live holder retired");
if(!await retireCheckoutSnapshotV1({workspace,state,id:dead}))throw Error("Unheld generation retained");
for(const id of [held,other,future,".t99999999-abandoned"])await access(join(base,id));
let removed=false;try{await access(join(base,dead));}catch{removed=true;}
if(!removed)throw Error("Retired generation remains");
let invalid=false;try{await retireCheckoutSnapshotV1({workspace,state,id:"../other"});}catch{invalid=true;}
if(!invalid)throw Error("Invalid generation accepted");
console.log("fixture passed");
