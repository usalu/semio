/** 🧪️ The closed blend-mode set in every schema leaf, against Sharp's independent mode names. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import sharp from "sharp";
import fixture from "./🔣️.json";
import compositing from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🧪️tests/🧫️fixtures/🔣️.json";
import artifact from "../../../🔣️.json";
import diff from "../../../🔺️diff/🔣️.json";
import mutation from "../🧬️schema/🔣️.json";
import {RASTER_BLEND_MODES} from "../../../🟦️.ts";
import {rasterLayerNodeFromJson} from "../../../../🚪️io/📝️text/📸️snapshot/🟦️.ts";

const enums=(value:unknown,key:string):unknown[][]=>{
  if(!value||typeof value!=="object")return [];
  return Object.entries(value).flatMap(([name,child])=>name===key&&child&&typeof child==="object"&&"enum" in child?[child.enum as unknown[]]:enums(child,key));
};
const layer=(blendMode:string)=>({kind:"pixel",id:"a",name:"A",visible:true,locked:false,opacity:1,width:1,height:1,imageKey:"a",blendMode,transform:{x:0,y:0,a:1,b:0,c:0,d:1}});

test("every schema leaf declares exactly the compositor's blend modes",()=>{
  expect([...RASTER_BLEND_MODES]).toEqual(fixture.modes);
  expect(compositing.blendModes).toEqual(fixture.modes);
  expect(enums(artifact,"blendMode")).toEqual([fixture.modes,fixture.modes,fixture.modes]);
  expect(enums(mutation,"newBlendMode")).toEqual([fixture.modes]);
  expect(enums(diff,"blendMode")).toEqual([[...fixture.modes,null]]);
  const graphql=readFileSync(new URL("../../../🔗️.graphql",import.meta.url),"utf8");
  expect(graphql.match(/enum RasterBlendMode \{([^}]*)\}/)![1]!.trim().split(/\s+/)).toEqual(fixture.modes);
  const proto=readFileSync(new URL("../../../🛰️.proto",import.meta.url),"utf8");
  const names=[...proto.matchAll(/RASTER_BLEND_MODE_(\w+) = \d+;/g)].map(match=>match[1]!.toLowerCase().replace(/_(\w)/g,(_,letter:string)=>letter.toUpperCase()));
  expect(names).toEqual(fixture.modes);
});

test("parsing a layer accepts the closed set and refuses every other name",()=>{
  for(const mode of fixture.modes)expect(rasterLayerNodeFromJson(layer(mode)).blendMode as string).toBe(mode);
  for(const mode of fixture.unknown)expect(()=>rasterLayerNodeFromJson(layer(mode))).toThrow();
});

test("sharp knows every separable mode under its own name",()=>{
  const separable=fixture.modes.slice(1,12).map(mode=>mode.replace(/[A-Z]/g,letter=>"-"+letter.toLowerCase()).replace("color-","colour-"));
  for(const mode of separable)expect(Object.values(sharp.blend)).toContain(mode);
});
