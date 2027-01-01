/** 🧪 Verifies the official IFC boiler's authored side and native texture content. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {integratedIfcPreview} from "./ifc-r378-integrated-preview.ts";

const directory=dirname(appPath),file=resolve(directory,"../🚪️io/texture-compose.ts"),fixture=resolve(directory,"../🧪️fixtures/official/tessellation-with-pixel-texture.ifc");
const {updates}=await integratedIfcPreview(),source=updates.get(file)!;
plugin({name:"official-ifc-texture-side",setup(build){
 build.onLoad({filter:/[/\\]texture-compose[.]ts$/u},({path})=>path===file?{contents:source,loader:"ts",resolveDir:dirname(file)}:undefined);
}});
const {composeIfcTextureFromOwnedStep}=await import(pathToFileURL(file).href);
const hash=(bytes:string)=>new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
test("positive and negative direct authored style retain the same IFC texels and UVs",async()=>{
 const original=await Bun.file(fixture).text();
 expect(hash(original)).toBe("522788afc44ba467730e2b8b521d4baa334df299598a6595ffd430c16a0f7e5e");
 const style="#52= IFCSURFACESTYLE($,.POSITIVE.,(#54,#55));";
 expect(original.split(style)).toHaveLength(2);
 const positive=(await composeIfcTextureFromOwnedStep(original,48n,51n,{},true)).artifact;
 expect(positive?.surfaceSide).toBe("positive");
 expect([positive?.width,positive?.height,positive?.rgba.length]).toEqual([256,256,262144]);
 const opposite=original.replace(style,()=>style.replace("POSITIVE","NEGATIVE"));
 const negative=(await composeIfcTextureFromOwnedStep(opposite,48n,51n,{},true)).artifact;
 expect(negative).toEqual({...positive,surfaceSide:"negative"});
 const unknown=original.replace(style,()=>style.replace("POSITIVE","MISSING"));
 const rejected=await composeIfcTextureFromOwnedStep(unknown,48n,51n,{},true);
 expect(rejected.artifact).toBeUndefined();
 expect(rejected.diagnostics.map(({code}:{code:string})=>code)).toContain("texture.transform-unsupported");
},30000);
