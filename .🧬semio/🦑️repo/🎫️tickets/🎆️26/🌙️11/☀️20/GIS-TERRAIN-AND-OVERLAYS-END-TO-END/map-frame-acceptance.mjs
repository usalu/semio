/** 🖼️ Requires a bounded canvas capture with visibly distinct pixels for the named signed map role. */
export async function paintedMapFrame(canvas,role,options={}){
 const now=options.now??Date.now,wait=options.wait??(ms=>new Promise(resolve=>setTimeout(resolve,ms))),log=options.log??(value=>console.log(JSON.stringify(value))),deadline=now()+(options.timeoutMs??10_000);let distinct=0;
 try{
  const {PNG}=await import("pngjs");
  while(now()<deadline){
   const image=PNG.sync.read(await canvas.screenshot({timeout:Math.max(1,deadline-now()),scale:"css",animations:"disabled"})),colors=new Set();
   for(let y=1;y<12;y++)for(let x=1;x<12;x++){const offset=(Math.floor(y*image.height/12)*image.width+Math.floor(x*image.width/12))*4;colors.add(`${image.data[offset]>>3},${image.data[offset+1]>>3},${image.data[offset+2]>>3}`);}
   distinct=colors.size;if(distinct>2)return {painted:true,distinct};await wait(Math.min(80,Math.max(0,deadline-now())));
  }
 }catch(error){log({event:"map-frame-unavailable",stage:"shell-map",role,reason:String(error)});throw new Error(`Signed Map ${role} did not produce a verified painted canvas`,{cause:error});}
 log({event:"map-frame-unavailable",stage:"shell-map",role,distinct});throw new Error(`Signed Map ${role} did not produce a verified painted canvas`);
}
