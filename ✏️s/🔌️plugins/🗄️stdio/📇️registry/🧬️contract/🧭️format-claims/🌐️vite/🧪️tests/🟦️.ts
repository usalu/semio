import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import {stdioFormatClaimsVitePluginV1} from "../🟦️.ts";
import {STDIO_FORMAT_CLAIMS_PATH,stdioFormatClaimsTextV1} from "../../📜️generate.ts";

test("the shared Vite plugin supplies the canonical claims only to their owning import",()=>{
 const root=resolve(import.meta.dir,"../".repeat(8)),plugin=stdioFormatClaimsVitePluginV1(root),catalog=resolve(root,STDIO_FORMAT_CLAIMS_PATH,"../..","🟦️.ts").replaceAll("\\","/");
 const id=plugin.resolveId!(fixture.source,catalog) as string;
 expect(id).toBeTruthy();expect(plugin.resolveId!(fixture.other,catalog)).toBeUndefined();expect(plugin.resolveId!(fixture.source,"/other/🟦️.ts")).toBeUndefined();
 const text=plugin.load!(id) as string;expect(text).toBe(stdioFormatClaimsTextV1(root));
 expect(new Ajv().validate({type:"object",required:["schema","formats"],properties:{schema:{const:fixture.schema},formats:{type:"array",minItems:1}}},JSON.parse(text))).toBe(true);
});
