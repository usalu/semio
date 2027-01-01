/** 🧪 Keeps the optional Type texture cache within its retained-memory budget. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/texture.ts");
const {canRetainIfcTypeTextures}=await import(pathToFileURL(path).href);
const layer=(width:number,height:number,count=0)=>({image:{width,height},corners:Array.from({length:count},()=>[0,0])});
const view=(...layers)=>({textures:new Map(layers.map((texture,i)=>[i,texture])),refused:false,transformed:false,findings:[]});

test("only small fully composed Type textures are retained",()=>{
 expect(canRetainIfcTypeTextures(undefined)).toBe(true);
 expect(canRetainIfcTypeTextures(view(layer(2,2,6)))).toBe(true);
 expect(canRetainIfcTypeTextures(view(layer(512,512)))).toBe(true);
 expect(canRetainIfcTypeTextures(view(layer(512,512,1)))).toBe(false);
 expect(canRetainIfcTypeTextures(view(layer(400,400),layer(400,400)))).toBe(false);
 expect(canRetainIfcTypeTextures(view({...layer(2,2,6),mixed:{}}))).toBe(false);
 expect(canRetainIfcTypeTextures({...view(layer(2,2,6)),refused:true})).toBe(false);
 expect(canRetainIfcTypeTextures({...view(layer(2,2,6)),transformed:true})).toBe(false);
});
