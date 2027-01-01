/** 🖼️ Owns bounded GPU image uploads across repeated viewport frames. */
type ImageSize=Readonly<{width:number;height:number}>;
type Stamp=Readonly<{width:number;height:number}>;
const owned=new WeakMap<ImageSize,Stamp>();

/** 🧾 Marks an image whose native texture producer finished writing its pixels. */
export function markOwnedViewportTexture(image:ImageSize):void{
 owned.set(image,{width:image.width,height:image.height});
}
function stampFor(image:ImageSize):Stamp|undefined{
 const stamp=owned.get(image);
 if(stamp?.width===image.width&&stamp.height===image.height)return stamp;
 owned.delete(image);
}

type Entry<I,Handle>={image:I;stamp?:Stamp;handle:Handle;bytes:number;leases:number;retained:boolean};

/** 🧹 Keeps current image pixels resident and evicts unused versions within one byte grant. */
export function createGpuTextureResidency<I extends ImageSize,Handle>(maxBytes:number,deleteHandle:(handle:Handle)=>void,maxHandles=32){
 if(!Number.isSafeInteger(maxBytes)||maxBytes<0||!Number.isSafeInteger(maxHandles)||maxHandles<1)throw new RangeError("GPU texture residency grant");
 const all=new Set<Entry<I,Handle>>(),residents=new Map<I,Entry<I,Handle>>();
 let bytes=0,proposals=0,closed=false;
 const releaseHandle=(entry:Entry<I,Handle>)=>{
  if(!all.delete(entry))return;
  bytes-=entry.bytes;
  deleteHandle(entry.handle);
 };
 const retire=(entry:Entry<I,Handle>)=>{
  if(residents.get(entry.image)===entry)residents.delete(entry.image);
  entry.retained=false;
  if(entry.leases===0)releaseHandle(entry);
 };
 const admit=(cost:number)=>{
  while(bytes+cost>maxBytes||all.size+proposals>=maxHandles){
   const idle=[...residents.values()].find(entry=>entry.leases===0);
   if(!idle)return false;
   retire(idle);
  }
  return !closed;
 };
 function begin(){
  const retainedByFrame=new Map<I,Entry<I,Handle>>();
  let finished=false;
  const acquire=(image:I,create:(image:I)=>Handle|undefined):Handle|undefined=>{
   if(closed||finished)return;
   const held=retainedByFrame.get(image);
   if(held)return held.handle;
   const stamp=stampFor(image),previous=residents.get(image);
   let entry=previous;
   if(previous&&previous.stamp!==stamp){retire(previous);entry=undefined;}
   if(!entry){
    const {width,height}=image,cost=4*width*height;
    if(!Number.isSafeInteger(width)||!Number.isSafeInteger(height)||width<1||height<1||
       !Number.isSafeInteger(cost)||cost>maxBytes||!admit(cost))return;
    proposals++;
    bytes+=cost;
    let handle:Handle|undefined;
    try{handle=create(image);}
    finally{
     proposals--;
     if(handle===undefined||closed||finished)bytes-=cost;
    }
    if(handle===undefined)return;
    if(closed||finished){deleteHandle(handle);return;}
    entry={image,stamp,handle,bytes:cost,leases:0,retained:stamp!==undefined};
    all.add(entry);
   }
   if(entry.retained){residents.delete(image);residents.set(image,entry);}
   entry.leases++;
   retainedByFrame.set(image,entry);
   return entry.handle;
  };
  const close=()=>{
   if(finished)return;
   finished=true;
   for(const entry of retainedByFrame.values())if(--entry.leases===0&&!entry.retained)releaseHandle(entry);
   retainedByFrame.clear();
  };
  return {acquire,close};
 }
 function dispose(){
  if(closed)return;
  closed=true;
  residents.clear();
  for(const entry of all)releaseHandle(entry);
 }
 return {begin,dispose};
}
