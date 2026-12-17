import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1}from"../../🟦️.ts";

test("a third-party package installed below the checkout stays outside a source closure",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"closure-installed-")));
 try{
  mkdirSync(join(root,"node_modules","tool-plugin"),{recursive:true});
  writeFileSync(join(root,"package.json"),'{"name":"fixture","private":true}');
  writeFileSync(join(root,"node_modules","tool-plugin","package.json"),'{"name":"tool-plugin","version":"1.0.0","main":"index.js"}');
  writeFileSync(join(root,"node_modules","tool-plugin","index.js"),"module.exports=1;");
  writeFileSync(join(root,"entry.ts"),'import plugin from "tool-plugin";export default plugin;\n');
  const paths=[...nxAuthorizerCapturedBytesV1(await captureNxAuthorizerSourcesV1(root,"entry.ts",AbortSignal.timeout(60000))).keys()];
  expect(paths).toEqual(["entry.ts","package.json"].filter(path=>paths.includes(path)));
  expect(paths.some(path=>path.includes("node_modules"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
},90000);
