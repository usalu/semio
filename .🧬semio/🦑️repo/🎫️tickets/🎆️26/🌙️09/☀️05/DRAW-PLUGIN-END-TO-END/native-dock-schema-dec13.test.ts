import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {fileURLToPath,pathToFileURL} from "node:url";
import {join,resolve} from "node:path";
import Ajv from "ajv";
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const landPath=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts");
Bun.plugin({name:"Private staged Land",setup(builder){builder.onLoad({filter:new RegExp("^"+RegExp.escape(landPath)+"$","u")},()=>({contents:readFileSync(join(generated,"gl.ts"),"utf8"),loader:"ts"}));}});
const land=await import(pathToFileURL(landPath).href);
test.each([["native-dock",186],["effective-frame",187],["read-only-router-dock",197],["scene-pan-admission",205]])("%s manifest satisfies both validators",(name,count)=>{
 const schema=JSON.parse(readFileSync(join(generated,"gd-land-schema.json"),"utf8"));
 const manifest=JSON.parse(readFileSync(join(generated,`guarded-draw-${name}-official-manifest-dec13.json`),"utf8"));
 expect(new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Stage"})(manifest)).toBe(true);
 expect(land.validateLandDocumentV1("Stage",manifest)).toEqual([]);
 expect(Object.keys(manifest.bases)).toHaveLength(count);
});
