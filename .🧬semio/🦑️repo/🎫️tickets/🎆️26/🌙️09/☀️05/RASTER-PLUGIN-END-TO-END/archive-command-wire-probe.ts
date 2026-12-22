import {encodeAppCommand,decodeAppCommand} from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
const pack=Array.from({length:1049216},(_,i)=>i%251),spr=Array.from({length:260},(_,i)=>(i*7)%251),wire=encodeAppCommand({LoadDocumentArchive:{seq:1,archive:{parent_pack:pack,parent_spr:spr,members:[]}}}),decoded=decodeAppCommand(wire);
if(!decoded||!("LoadDocumentArchive" in decoded))throw Error("wrong command");
const archive=decoded.LoadDocumentArchive.archive;
if(archive.parent_pack.length!==pack.length||archive.parent_spr.length!==spr.length||archive.parent_pack.some((x,i)=>x!==pack[i])||archive.parent_spr.some((x,i)=>x!==spr[i]))throw Error("wire mismatch");
console.log(JSON.stringify({wire:wire.length,pack:archive.parent_pack.length,spr:archive.parent_spr.length}));
