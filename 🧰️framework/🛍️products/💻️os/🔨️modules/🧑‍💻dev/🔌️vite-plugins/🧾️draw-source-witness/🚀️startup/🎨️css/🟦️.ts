import postcss from "postcss";

/** 🎨️ Detects CSS import at-rules, including escaped CSS identifiers. */
export function hasDrawStartupCssImport(css:string):boolean{
 let found=false;
 postcss.parse(css).walkAtRules(rule=>{
  const name=rule.name.replace(/\\([0-9a-f]{1,6})(?:\r\n|[\t\n\f\r ])?|\\([^\n\r\f0-9a-f])/giu,(_match,hex:string|undefined,other:string|undefined)=>{
   if(other!==undefined)return other;
   const point=parseInt(hex!,16);
   return point===0||point>0x10ffff||(point>=0xd800&&point<=0xdfff)?"\ufffd":String.fromCodePoint(point);
  });
  if(name.toLowerCase()==="import")found=true;
 });
 return found;
}
