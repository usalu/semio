/** 🎯️ Finds the first fully filled pixel neighborhood in screenshot coordinates. */
export function filledInterior(pixels,width,height,color,tolerance,radius){
 if(!Number.isInteger(width)||!Number.isInteger(height)||width<1||height<1||pixels.length!==width*height*4||!Number.isInteger(radius)||radius<1)throw Error("Valid screenshot pixels and positive neighborhood required");
 for(let y=radius;y<height-radius;y++)for(let x=radius;x<width-radius;x++){
  let matches=true;
  for(let dy=-radius;dy<=radius&&matches;dy++)for(let dx=-radius;dx<=radius;dx++){const index=((y+dy)*width+x+dx)*4;if(pixels[index+3]!==255||color.some((value,channel)=>Math.abs(pixels[index+channel]-value)>tolerance)){matches=false;break;}}
  if(matches)return {x,y};
 }
 return undefined;
}
