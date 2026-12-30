import type { TreeDataItem, TreeDataSection } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/📋️data/🟦️.ts";

export type ObjectInput={id:string;hidden:boolean;link:boolean;label:{en:string;de:string}};
export type Intent={kind:"select"|"follow";object:string};
type Logical={id:string;label:string;intent?:Intent};

/** 🪟️ Ticket model of a flat indexed text-layer section and its original object actions. */
export function textWindow(objects:readonly ObjectInput[],locale:"en"|"de",offset:number,wanted:number,budget:number,report:boolean,send:(intent:Intent)=>void):{section:TreeDataSection;logical:Logical[];nodeCount:number} {
  const logical:Logical[] = [
    {id:"fact-title",label:locale==="en"?"Title":"Titel"},
    {id:"fact-language",label:locale==="en"?"Language":"Sprache"},
    {id:"fact-tagged",label:locale==="en"?"Tagged PDF":"Getaggtes PDF"},
    {id:"fact-page",label:locale==="en"?"Page":"Seite",intent:{kind:"select",object:"p0:paper"}},
  ];
  for (const [ordinal,object] of objects.entries()) {
    if(object.hidden)continue;
    logical.push({id:"object-"+ordinal,label:object.label[locale],intent:{kind:"select",object:object.id}});
    if(object.link)logical.push({id:"follow-"+ordinal,label:(locale==="en"?"Follow link: ":"Link folgen: ")+object.label[locale],intent:{kind:"follow",object:object.id}});
  }
  if(!Number.isSafeInteger(offset)||offset<0||!Number.isSafeInteger(wanted)||wanted<0||!Number.isSafeInteger(budget)||budget<3+Number(report))throw Error("invalid window");
  const start=Math.min(offset,logical.length),count=Math.min(wanted,logical.length-start,budget-3-Number(report));
  const items:TreeDataItem[]=logical.slice(start,start+count).map(row=>({id:row.id,label:row.label,...(row.intent?{onClick:()=>send(row.intent!)}:{})}));
  const section:TreeDataSection={id:"pdf-text-rows",label:locale==="en"?"Page text":"Seitentext",defaultOpen:true,items,window:{total:logical.length,offset:start,rowExtent:"standard"},windowKey:"pdf-text-rows",windowPath:"pdf-text-rows"};
  return {section,logical,nodeCount:3+Number(report)+items.length};
}
