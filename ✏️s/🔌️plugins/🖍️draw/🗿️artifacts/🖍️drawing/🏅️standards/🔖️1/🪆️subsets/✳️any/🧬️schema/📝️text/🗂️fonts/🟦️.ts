/** 🗂️ The fonts a drawing carries: the asset, a text's reference to one, the searchable font list, the stand-in for a missing font and the stepped intake of a font file. */
import {admitFont,chooseFace,fontFamilies,type FontMessage} from "../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🗂️library/🟦️.ts";
import type {FontIdentity} from "../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🪪️identity/🟦️.ts";
import {ByteTreeJob} from "../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🗃️byte-reference/🟦️.ts";

export interface DrawingFontAsset {family:string;style:string;weight:number;italic:boolean;root:string;byteSize:number}
export interface DrawingTextFont {family:string}
export type FontEntry={family:string;bundled:string|null;weights:number[];italic:boolean;missing:boolean};
export type CarriedFace=readonly[id:string,family:string,weight:number,italic:boolean];
const faces=(carried:readonly CarriedFace[])=>carried.map(([,family,weight,italic])=>({family,weight,italic,style:`${weight}${italic?" italic":""}`}));
const order=(a:string,b:string)=>a<b?-1:a>b?1:0;

/** ✅️ A carried font file as a drawing records it, read from untrusted data. */
export function parseDrawingFontAsset(value:unknown):DrawingFontAsset{
  const font=value as DrawingFontAsset|null,bytes=(text:unknown)=>typeof text==="string"?new TextEncoder().encode(text).length:Infinity;
  if(typeof font!=="object"||font===null||Object.keys(font).some(key=>!["family","style","weight","italic","root","byteSize"].includes(key))||!bytes(font.family)||bytes(font.family)>512||bytes(font.style)>512||!Number.isInteger(font.weight)||font.weight<1||font.weight>1000||typeof font.italic!=="boolean"||!/^[0-9a-f]{64}$/.test(font.root)||!Number.isInteger(font.byteSize)||font.byteSize<1||font.byteSize>33554432)throw Error("drawing.font.invalid-asset");
  return{family:font.family,style:font.style,weight:font.weight,italic:font.italic,root:font.root,byteSize:font.byteSize};
}
/** ✅️ A carried family reference read from untrusted data. */
export function parseDrawingTextFont(value:unknown):DrawingTextFont{
  const font=value as DrawingTextFont|null;
  if(typeof font!=="object"||font===null||Object.keys(font).some(key=>key!=="family")||typeof font.family!=="string"||font.family.length===0||new TextEncoder().encode(font.family).length>512)throw Error("drawing.text.invalid-font");
  return{family:font.family};
}
/** 📇️ Bundled families first, then carried ones by name, then the families texts name that nothing carries. */
export function fontEntries(bundled:readonly(readonly[reference:string,name:string,italic:boolean])[],carried:readonly CarriedFace[],named:readonly string[],query:string):FontEntry[]{
  const entries:FontEntry[]=bundled.map(([reference,family,italic])=>({family,bundled:reference,weights:[400],italic,missing:false}));
  for(const family of fontFamilies(faces(carried)))entries.push({family:family.name,bundled:null,weights:[...new Set(family.faces.map(face=>face.weight))],italic:family.faces.some(face=>face.italic),missing:false});
  for(const family of [...new Set(named)].filter(name=>!carried.some(face=>face[1]===name)).sort(order))entries.push({family,bundled:null,weights:[],italic:false,missing:true});
  const wanted=query.trim().toLowerCase();
  return entries.filter(entry=>entry.family.toLowerCase().includes(wanted));
}
export type ResolvedFont={asset:string|null;notice:FontMessage|null};
/** 🔎️ Resolves a text's carried family at the text's weight and slant; `fallback` is the name of its bundled family. */
export function resolveTextFont(font:DrawingTextFont|undefined,weight:number,italic:boolean,fallback:string,carried:readonly CarriedFace[]):ResolvedFont{
  if(font===undefined)return{asset:null,notice:null};
  const choice=chooseFace(fontFamilies(faces(carried)),font.family,weight,italic,"");
  if(choice!==null)return{asset:carried[choice.face]![0],notice:choice.notice};
  return{asset:null,notice:{en:`The font ${font.family} is missing; showing ${fallback} instead. The text keeps ${font.family} until you choose another font.`,de:`Die Schrift ${font.family} fehlt; stattdessen wird ${fallback} angezeigt. Der Text behält ${font.family}, bis du eine andere Schrift wählst.`}};
}
/** ⏳️ One font file on its way into a drawing: admitted first, then fed to the byte tree one chunk per step. Dropping it cancels. */
export class FontIntake{
  private readonly identity:FontIdentity;private readonly tree:ByteTreeJob;private taken=0;
  private readonly bytes:Uint8Array;
  constructor(bytes:Uint8Array,held:readonly FontIdentity[],heldBytes:number){this.bytes=bytes;this.identity=admitFont(bytes,held,heldBytes);this.tree=new ByteTreeJob(bytes.length);}
  get progress():number{return this.taken;}
  /** 👣️ The next chunk and its address, for the caller to store; `null` when done. */
  step():{address:string;chunk:Uint8Array}|null{
    const length=this.tree.nextLength;
    if(length===undefined)return null;
    const chunk=this.bytes.subarray(this.taken,this.taken+length),address=this.tree.push(chunk);
    this.taken+=length;
    return{address,chunk};
  }
  /** 🏁️ The asset and the root blob to store under its root. */
  finish():{asset:DrawingFontAsset;root:Uint8Array}{
    const{reference,root}=this.tree.finish(),{family,style,weight,italic}=this.identity;
    return{asset:{family,style,weight,italic,root:reference.root,byteSize:reference.byteSize},root};
  }
}
