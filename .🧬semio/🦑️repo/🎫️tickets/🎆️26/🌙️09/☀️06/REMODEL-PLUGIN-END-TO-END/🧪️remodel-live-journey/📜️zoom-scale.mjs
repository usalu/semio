/** 🔎️ Registers the fixed fixture around the canvas center and reports its directional scale. */
export function estimateZoomV1(before,after,width,height){
 if(before.length!==width*height*4||after.length!==before.length||width<10||height<10)throw Error("matching finite RGBA images required");
 let bestScale=1,best=Infinity,unchanged=0;
 for(let step=0;step<=20;step++){
  const scale=1+step*.02;let error=0,count=0;
  for(let y=Math.floor(height*.2);y<height*.7;y+=3)for(let x=Math.floor(width*.3);x<width*.65;x+=3){
   const sx=Math.round(width/2+(x-width/2)/scale),sy=Math.round(height/2+(y-height/2)/scale),i=(y*width+x)*4,j=(sy*width+sx)*4;
   for(let c=0;c<3;c++)error+=(before[j+c]-after[i+c])**2;count++;
  }
  error/=count;if(step===0)unchanged=error;if(error<best){best=error;bestScale=scale;}
 }
 return {scale:bestScale,unchangedError:unchanged,registeredError:best};
}

/** 📈️ Requires a meaningful zoom-in and better registration than an unchanged view. */
export function isZoomInV1(result){return result.scale>=1.08&&result.scale<=1.36&&result.unchangedError>0&&result.registeredError<result.unchangedError*.5;}
