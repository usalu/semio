/** 🛡️ Form the helmet and breastplate as octagonal sections on their native bones. */
import type { Sheet, V } from "./🧰️bench-b.ts";
import { shell } from "./🧰️bench-d.ts";
export type Section = readonly [centreV:number, widthRatio:number, ...stations:V[]];
export function panel(sheet:Sheet,id:string,section:Section):void{
 const original=sheet.body.find(p=>p.id===id);
 if(!original)throw Error("Missing panel "+id);
 const region=new Set([id,id+"-l",id+"-r",id+"-cheek-l",id+"-cheek-r",id+"-flank-l",id+"-flank-r"]);
 const views=["elevation","front","plan"] as const;
 const z=views.map(v=>Number(sheet.geometry[v].find(s=>s.id===id)?.z??4)) as [number,number,number];
 for(const list of [sheet.body,...views.map(v=>sheet.geometry[v])])for(let i=list.length-1;i>=0;i--)if(region.has(String(list[i]!.id)))list.splice(i,1);
 const [v,ls,...stations]=section;
 shell(sheet,String(original.bone),id,String(original.swatch),z,stations,{ls,at:[v,0],material:String(original.material),...(original.weights?{weights:original.weights as {bone:string;weight:number}[]}: {})});
}