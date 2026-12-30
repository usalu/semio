import work from "./🔣️.json" with {type:"json"};

const root=work.root.split("/"),places=work.places.map(place=>[...root,...place.split("/")]);
const segments=(path:string):readonly string[]=>path.split(/[\\/]+/u).filter(part=>part!==""&&part!==".");

/** 🛟️ The folders of a checkout's state, relative to the checkout, that may hold the only copy of somebody's work.
 * @see ./🔣️.json */
export const WORK_PLACES_V1:readonly string[]=Object.freeze(places.map(parts=>parts.join("/")));

/** 🛟️ How a path meets such a folder of any checkout: it is one or lies in one (`inside`), it is a folder of the state that holds one (`holds`), or neither (`undefined`). By the names alone, so the answer needs no disk and is the same for every caller.
 * @see ../../../../🏗️build/🧺️fleet-collect/🧪️tests/🛟️work-stays/🟦️.ts */
export function workAtV1(path:string):"inside"|"holds"|undefined{
 const parts=segments(path);
 for(const place of places)for(let from=0;from<parts.length;from++){
  const shared=place.findIndex((name,index)=>parts[from+index]!==name);
  if(shared===-1)return"inside";
  if(shared>0&&from+shared===parts.length)return"holds";
 }
 return undefined;
}

const both=(key:keyof typeof work.texts,name:string,value:string):string=>(["en","de"] as const).map(language=>work.texts[key][language].replaceAll("{"+name+"}",value)).join(" / ");

/** 🛑️ Refuses the removal of a path that is, lies in or holds such a folder; every removal of the collectors asks it first. */
export function requireNoWorkV1(path:string):void{if(workAtV1(path)!==undefined)throw Error(both("removal","path",path));}

/** 🗣️ Why a name given to `--area` or `--except` is refused when it means such a folder, `undefined` for any other name. */
export function workAreaRefusalV1(id:string):string|undefined{
 const names=new Set([...work.writers,...work.places,...work.places.map(place=>place.split("/").at(-1)!),...WORK_PLACES_V1]);
 return names.has(id)?both("area","id",id):undefined;
}
