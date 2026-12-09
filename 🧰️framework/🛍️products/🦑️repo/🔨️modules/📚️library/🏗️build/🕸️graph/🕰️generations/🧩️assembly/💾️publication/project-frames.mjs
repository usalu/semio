import {aborted} from "../../🧱️guards/🟨️.mjs";

/** 🧭️ Builds a bounded index of owner neighbors and assembly byte windows. */
export function projectFrameIndexV1(owners,budget,signal){
 let frames=budget>=2?Object.create(null):undefined,bytes=2;
 const sizes=new Map();
 const put=(name,row)=>{
  if(!frames)return;
  const size=Buffer.byteLength(JSON.stringify(name))+1+Buffer.byteLength(JSON.stringify(row));
  const previous=sizes.get(name);
  bytes+=size-(previous??0)+(previous===undefined&&sizes.size?1:0);
  if(bytes>budget){frames=undefined;sizes.clear();return;}
  frames[name]=row;sizes.set(name,size);
 };
 return {
  visit(owner){
   aborted(signal);
   if(!frames)return;
   const neighbors=[...new Set(owner.edges.map(edge=>edge.target).filter(target=>target==="*"||Object.hasOwn(owners,target)))].sort();
   put(owner.name,{neighbors});
  },
  member(name,offset,length,sha256){
   aborted(signal);
   if(frames&&Object.hasOwn(frames,name))put(name,{...frames[name],offset,length,sha256});
  },
  get value(){return frames;}
 };
}
