import {isAbsolute,join,relative,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

type TextV1=Readonly<{en:string;de:string}>;
type RowV1=Readonly<{kind:string;path:string}>;
const fill=(template:string,values:Readonly<Record<string,string|number>>)=>template.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]));

/** 📌️ What one plan knows about the build infrastructure it is pinned to: which paths belong to it, the verdicts its rows already got during this plan and the rows it deferred.
 * @see ./🧪️tests/🟦️.ts */
export type PlanPinV1=Readonly<{
  pinned:(path:string)=>boolean;
  hold:(rows:readonly unknown[],probe:(rows:readonly unknown[])=>Promise<boolean>)=>Promise<boolean>;
}>;

/** 📌️ Pins a plan to the build infrastructure below `roots`: a path below a root is pinned; a pinned row that held when the plan first checked it keeps holding for the whole plan (edits after that are deferred to the next generation), a pinned row that did not hold is observed anew and holds from then on. Rows outside the roots are checked every time.
 * @see ./🧪️tests/🟦️.ts */
export function createPlanPinV1(roots:readonly string[]):PlanPinV1{
  const bases=roots.map(root=>root.endsWith(sep)?root:root+sep),held=new WeakSet<object>();
  const pinned=(path:string)=>isAbsolute(path)&&bases.some(base=>path.startsWith(base));
  const isPinned=(row:unknown)=>typeof (row as RowV1|null)?.path==="string"&&pinned((row as RowV1).path);
  return {
    pinned,
    async hold(rows,probe){
      let check:unknown[]|undefined;const fresh:object[]=[];
      for(let at=0;at<rows.length;at++){
        const row=rows[at];
        if(isPinned(row)){
          if(held.has(row as object)){check??=rows.slice(0,at);continue;}
          fresh.push(row as object);
        }
        check?.push(row);
      }
      const candidates=check??rows;
      if(candidates.length===0)return true;
      if(!await probe(candidates))return false;
      for(const row of fresh)held.add(row);
      return true;
    },
  };
}

/** 📌️ The roots a plan pins: the directory of the build library itself, `up` levels above the module that asks.
 * @see ./🧪️tests/🟦️.ts */
export function planPinRootsV1(moduleDirectory:string,up:number):string[]{
  let root=moduleDirectory;for(let level=0;level<up;level++)root=join(root,"..");
  return [root];
}

/** 🗣️ The bilingual line of a plan that sealed with pinned build infrastructure that changed meanwhile.
 * @see ./🧪️tests/🟦️.ts */
export function planPinDeferredTextV1(paths:readonly string[],owners:number,root:string):TextV1{
  const first=paths.slice(0,3).map(path=>isAbsolute(path)?relative(root,path):path).join(", "),values={paths:paths.length,first,owners},texts=schema.$defs.Texts.const.deferred;
  return {en:fill(texts.en,values),de:fill(texts.de,values)};
}
