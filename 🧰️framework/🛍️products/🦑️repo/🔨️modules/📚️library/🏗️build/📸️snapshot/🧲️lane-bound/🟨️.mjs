import{readFileSync}from"node:fs";
import{isAbsolute,join,relative,sep}from"node:path";
import policy from"../🔣️.json"with{type:"json"};
const names=policy.environment,workspace="SEMIO_WORKSPACE_ROOT",receipts=new Map();
const text=value=>typeof value==="string"&&isAbsolute(value);
function laneOf(environment){
 const file=environment[names.receipt];if(typeof file!=="string"||!file)return undefined;
 if(!receipts.has(file)){
  let lane;try{const value=JSON.parse(readFileSync(file,"utf8"));if(value?.mode==="root"&&text(value.liveRoot)&&text(value.snapshotRoot))lane=Object.freeze({live:value.liveRoot,snapshot:value.snapshotRoot});}catch{}
  receipts.set(file,lane);
 }
 const lane=receipts.get(file);
 return environment[workspace]===undefined||environment[workspace]===lane?.snapshot?lane:undefined;
}

/** 🧭️ Checks whether the path is the workspace root of the admitted immutable snapshot lane. */
export function isSnapshotLaneRootV1(path,environment=process.env){
 const lane=laneOf(environment);
 return lane!==undefined&&text(path)&&relative(lane.snapshot,path)==="";
}
/** 🧲️ Binds a path of the live tree to the immutable lane a snapshot root run executes: the implementation stamps and projection sources of such a run name the lane's own files, so a landing in the live tree never retires it. Any other path and every live run answer the path unchanged.
 * @see ../🧪️tests/🟦️.ts */
export function laneBoundPathV1(path,environment=process.env){
 const lane=laneOf(environment);if(!lane||!text(path))return path;
 const inside=(root,value)=>{const distance=relative(root,value);return distance!==".."&&!distance.startsWith(".."+sep)&&!isAbsolute(distance);};
 if(inside(lane.snapshot,path))return path;
 const distance=relative(lane.live,path);
 return distance===""?lane.snapshot:distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance)?path:join(lane.snapshot,distance);
}
