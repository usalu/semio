/** 🎯 Counts every fiducial independently in one decoded image pass. */
export function countFiducialsV1(data, colours, tolerance) {
 const counts=colours.map(()=>0);
 for(let i=0;i<data.length;i+=4){
  if(data[i+3]<=240)continue;
  for(let n=0;n<colours.length;n++){
   const colour=colours[n];
   if(Math.abs(data[i]-colour[0])<=tolerance&&Math.abs(data[i+1]-colour[1])<=tolerance&&Math.abs(data[i+2]-colour[2])<=tolerance)counts[n]++;
  }
 }
 return counts;
}
