export function planPreviews(request) {
  const { budgetBytes, images } = request;
  if (!Number.isSafeInteger(budgetBytes) || budgetBytes < 0 || !Array.isArray(images)) throw Error("invalid preview plan");
  const ordered = [...images].sort((a,b) => a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
  for (let i=0;i<ordered.length;i++) {
    const r=ordered[i];
    if (!r.id || (i>0 && ordered[i-1].id===r.id) || !Number.isSafeInteger(r.width) || r.width<1 || r.width>2048 || !Number.isSafeInteger(r.height) || r.height<1 || r.height>2048 || !Number.isSafeInteger(r.visiblePixels) || r.visiblePixels<0 || r.visiblePixels>4294967295) throw Error("invalid preview input");
  }
  const budget=Math.floor(budgetBytes/4);
  if (budget<ordered.length) return {kind:"insufficient", minimumBytes:ordered.length*4};
  const pixels=ordered.reduce((n,r)=>n+r.width*r.height,0);
  if (pixels<=budget) return {kind:"ready", images:ordered.map(r=>({id:r.id,width:r.width,height:r.height}))};
  const size=(r,level)=>{const scale=Math.min(1,Math.sqrt(level*Math.max(1,r.visiblePixels)/(r.width*r.height)));return [Math.max(1,Math.floor(r.width*scale)),Math.max(1,Math.floor(r.height*scale))]};
  let lo=0, hi=ordered.reduce((n,r)=>Math.max(n,r.width*r.height/Math.max(1,r.visiblePixels)),0);
  for(let i=0;i<80;i++){const mid=(lo+hi)/2;let total=0;for(const r of ordered){const [w,h]=size(r,mid);total+=w*h}if(total<=budget)lo=mid;else hi=mid;}
  return {kind:"ready",images:ordered.map(r=>{const [width,height]=size(r,lo);return {id:r.id,width,height}})};
}
