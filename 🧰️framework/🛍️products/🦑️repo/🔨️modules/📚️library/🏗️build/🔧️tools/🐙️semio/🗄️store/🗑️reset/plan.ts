import schema from "./🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

export const policy = schema.definitions.Policy.const;
export const operation = schema.definitions.Request.properties.operation.const;
export type Row = Readonly<{path:string;kind:"directory"|"read-only-directory"|"leaf"}>;
export type Plan = Readonly<{permissions:number[];remove:number[]}>;

const invalid = () => refuseBuildV1("invalid","tools.invalid-semio-products-reset-census-or-plan");
const depth = (path:string) => path.split("/").length - 1;
const pathPattern = new RegExp(schema.definitions.Request.properties.rows.items.properties.path.pattern, "u");

/** 📋️ Checks a complete original census and plans the same finite effects without the native actor. */
export function planSemioProductsResetV1(rows:readonly Row[], check:()=>void):Plan {
 if(rows.length > policy.maximumEntries) throw invalid();
 const paths = new Map<string,Row["kind"]>();
 const levels = new Map<number,number[]>(), permissions = new Map<number,number[]>();
 const append = (layers:Map<number,number[]>, level:number, index:number) => {
  const values = layers.get(level);
  if(values) values.push(index);
  else layers.set(level,[index]);
 };
 for(const [index,row] of rows.entries()){
  check();
  if(Object.keys(row).length!==2 || !["directory","read-only-directory","leaf"].includes(row.kind) ||
   row.path.length>policy.maximumPath || !pathPattern.test(row.path) ||
   row.path.split("/").some(name=>name==="."||name==="..") || paths.has(row.path)) throw invalid();
  paths.set(row.path,row.kind);
  const level = depth(row.path);
  append(levels,level,index);
  if(row.kind==="read-only-directory") append(permissions,level,index);
 }
 for(const path of paths.keys()){
  check();
  const at=path.lastIndexOf("/");
  if(at>=0){
   const parent=paths.get(path.slice(0,at));
   if(parent!=="directory"&&parent!=="read-only-directory") throw invalid();
  }
 }
 check();
 return {
  permissions:[...permissions.keys()].sort((a,b)=>a-b).flatMap(level=>permissions.get(level)!),
  remove:[...levels.keys()].sort((a,b)=>b-a).flatMap(level=>levels.get(level)!),
 };
}

/** 🪪️ Accepts only a complete execution order over the Original's exact observed records. */
export function readSemioProductsResetPlanV1(rows:readonly Row[], value:unknown, check:()=>void):Plan {
 if(!value||typeof value!=="object"||Object.keys(value).length!==2||!("remove" in value)||!("permissions" in value)) throw invalid();
 const {remove,permissions}=value;
 const count=rows.reduce((total,row)=>total+Number(row.kind==="read-only-directory"),0);
 function inspect(order:unknown,size:number,permission:boolean):number[]{
  if(!Array.isArray(order)||order.length!==size) throw invalid();
  let lastDepth=0,lastIndex=-1;
  for(const index of order){
   check();
   if(!Number.isSafeInteger(index)||index<0||index>=rows.length||
    permission&&rows[index]!.kind!=="read-only-directory") throw invalid();
   const level=depth(rows[index]!.path)*(permission?1:-1);
   if(lastIndex>=0&&(level<lastDepth||level===lastDepth&&index<=lastIndex)) throw invalid();
   lastDepth=level;lastIndex=index;
  }
  return order as number[];
 }
 return {permissions:inspect(permissions,count,true),remove:inspect(remove,rows.length,false)};
}
