import type {ChangeCursorV1} from "./🟦️.ts";

/** 🕳️ Exact watcher exclusions that the projection owner independently proves opaque, including their aliases and ancestor effects. */
export type ChangeCoverageV1=Readonly<{rooted:readonly string[];names:readonly string[]}>;

const aliasUnknown=/[^\x00-\x7f]/u;
const valid=(value:unknown):value is string=>typeof value==="string"&&value.length>0&&value.length<=4096
 &&!/[\\:\u0000\uD800-\uDFFF]/u.test(value)&&value.split("/").every(part=>part!==""&&part!=="."&&part!=="..");
const validName=(name:unknown):name is string=>valid(name)&&!name.includes("/")&&name.length<=255;
const contains=(ancestor:string,path:string)=>ancestor===""||ancestor===path||path.startsWith(ancestor+"/");
const overlaps=(left:string,right:string,insensitive:boolean):boolean=>{
 if(insensitive&&(aliasUnknown.test(left)||aliasUnknown.test(right)))return true;
 const a=insensitive?left.toLowerCase():left,b=insensitive?right.toLowerCase():right;
 return contains(a,b)||contains(b,a);
};

/** 🔎️ Returns the first watcher exclusion the projection does not cover, or an empty string for invalid input. */
export function uncoveredChangePathV1(watch:ChangeCoverageV1,scopes:readonly string[],opaque:ChangeCoverageV1,insensitive:boolean):string|undefined{
 if(scopes.length===0||!scopes.every(scope=>scope===""||valid(scope))||!watch.rooted.every(valid)||!watch.names.every(validName)||!opaque.rooted.every(valid)||!opaque.names.every(validName))return "";
 return watch.rooted.find(root=>!opaque.rooted.includes(root)&&scopes.some(scope=>overlaps(scope,root,insensitive)))
  ??watch.names.find(name=>!opaque.names.includes(name));
}

/** 🪪️ A declared and portable journal cursor. */
export const validProjectionCursorV1=(cursor:unknown):cursor is ChangeCursorV1=>{
 if(typeof cursor!=="object"||cursor===null||Object.keys(cursor).length!==2)return false;
 const {epoch,seq}=cursor as Partial<ChangeCursorV1>;
 return typeof epoch==="string"&&/^[a-f0-9]{16}$/u.test(epoch)&&typeof seq==="number"&&Number.isSafeInteger(seq)&&seq>=0;
};

/** 🔏️ A scan can be published or reused only across a clean forward fence in the same epoch with a stable physical identity. */
export function validProjectionFenceV1(identityBefore:string,identityAfter:string,before:ChangeCursorV1,after:ChangeCursorV1,touched:boolean):boolean{
 return !touched&&identityBefore.length>0&&identityBefore.length<=4096&&identityBefore===identityAfter
  &&validProjectionCursorV1(before)&&validProjectionCursorV1(after)&&before.epoch===after.epoch&&after.seq>before.seq;
}
