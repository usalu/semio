export function rasterAxWitness(text:string):any {
  try {const value=JSON.parse(text);return value?.schema==="raster.document"&&typeof value.id==="string"&&Array.isArray(value.layers)?value:null;} catch {}
  const header=/^\{"schema":"raster\.document","id":("(?:[^"\\]|\\.)*"),"title":("(?:[^"\\]|\\.)*"),"layers":\[/.exec(text);
  if(!header)return null;
  const start=header[0].length;if(text[start]!=="{")return null;
  let depth=0,quoted=false,escaped=false,end=-1;
  for(let i=start;i<text.length;i++){const c=text[i];if(quoted){if(escaped)escaped=false;else if(c==="\\")escaped=true;else if(c==="\"")quoted=false;continue;}if(c==="\""){quoted=true;continue;}if(c==="{")depth++;else if(c==="}"&&--depth===0){end=i+1;break;}}
  if(end<0||![",","]"].includes(text[end]??""))return null;
  try{const id=JSON.parse(header[1]!),title=JSON.parse(header[2]!),first=JSON.parse(text.slice(start,end));if(typeof id!=="string"||typeof title!=="string"||!first||typeof first!=="object"||Array.isArray(first)||typeof first.id!=="string"||typeof first.kind!=="string")return null;return {schema:"raster.document",id,title,layers:[first],truncated:true};}catch{return null;}
}
