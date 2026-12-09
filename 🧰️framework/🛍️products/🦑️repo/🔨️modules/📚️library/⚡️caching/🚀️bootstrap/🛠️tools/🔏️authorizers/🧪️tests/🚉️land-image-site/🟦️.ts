import{expect,test}from"bun:test";
import{dirname,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import{readFileSync}from"node:fs";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1}from"../../🟦️.ts";
import{astSitesV1}from"../../🧭️sites/🧪️tests/🔭️oracle/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json";

/** 🚉️ The land tool image loads its command after it has captured it: the import is computed, so the sealed capture refuses it unless ComputedImportSites names the command as a root. @see ../../🧬️schema/🔣️.json */
const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,"../../../../../../../../../../.."),library="\u{1F9F0}️framework/\u{1F6CD}️products/\u{1F991}️repo/\u{1F528}️modules/\u{1F4DA}️library/",image=library+"\u{1F3D7}️build/\u{1F689}️land/\u{1F9CA}️image/\u{1F7E6}️.ts",command=library+"\u{1F3D7}️build/\u{1F689}️land/⌨️command/\u{1F7E6}️.ts";
const table=schema.$defs.ComputedImportSites.const as readonly {owner:string;count:number;roots:readonly string[]}[];

test("the land image's computed command import is declared with the command as its root",()=>{
 const row=table.find(item=>item.owner===image);
 expect(row).toBeDefined();
 expect(row!.roots).toEqual([command]);
 const computed=astSitesV1(image,readFileSync(resolve(root,image),"utf8")).filter(site=>site.form==="computed"&&site.kind==="dynamic");
 expect(row!.count).toBe(computed.length);
});

test("capturing the land image entry reaches the land command through its declared root",async()=>{
 const paths=[...nxAuthorizerCapturedBytesV1(await captureNxAuthorizerSourcesV1(root,image,AbortSignal.timeout(120000),{installed:true})).keys()];
 expect(paths).toContain(image);
 expect(paths).toContain(command);
},400000);
