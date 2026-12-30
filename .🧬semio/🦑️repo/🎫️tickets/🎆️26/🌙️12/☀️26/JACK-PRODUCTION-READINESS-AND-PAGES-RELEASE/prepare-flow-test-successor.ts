import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),parent=join(generated,"py"),stage=join(generated,"q1"),pending=stage+"-tmp",h=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");
const parentBytes=await readFile(join(parent,"stage.json"));assert.equal(h(parentBytes),"5792e8df4804dbabdab3300816658607f6ebc8c90efd9c2d9a441740cc40a554");
const data=JSON.parse(parentBytes.toString()) as {bases:Record<string,string|null>;blobs:Record<string,string>};
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/🏗️build/🧪️tests/🟦️.ts",before=await readFile(resolve(root,path)),source=before.toString();
const old=String.raw`expect(source).toMatch(/publishFlowBrowserPackage\(capture,\s*this\.invocation,\s*undefined,\s*bundled,\s*taskSource\)/u);`;
assert.equal(source.split(old).length,2,"unique obsolete assertion");
const replacement=`const calls:ts.CallExpression[]=[];const tree=ts.createSourceFile(expectedProducer,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="publishFlowBrowserPackage")calls.push(node);ts.forEachChild(node,visit)};visit(tree);expect(calls).toHaveLength(1);const call=calls[0]!;expect(call.arguments).toHaveLength(3);expect(call.arguments[0]!.getText(tree)).toBe("capture");expect(call.arguments[1]!.getText(tree)).toBe("this.invocation");const options=call.arguments[2]!;expect(ts.isObjectLiteralExpression(options)).toBe(true);if(!ts.isObjectLiteralExpression(options))throw Error("Publication options object required");expect(options.properties.map(property=>property.getText(tree))).toEqual(["bundled","taskSource","onPublished"]);`;
const after=Buffer.from(source.replace(old,()=>replacement));assert.notEqual(h(before),h(after));assert(!(path in data.bases));
const bases={...data.bases,[path]:h(before)},blobs={...data.blobs,[path]:h(after)};await assert.rejects(lstat(stage),{code:"ENOENT"});await mkdir(pending);
try{
 await mkdir(join(pending,"base"));await mkdir(join(pending,"blob"));
 for(const [name,digest] of Object.entries(blobs)){const live=resolve(root,name),base=bases[name]!;if(base===null)await assert.rejects(lstat(live),{code:"ENOENT"});else assert.equal(h(await readFile(live)),base,name);const content=name===path?after:await readFile(join(parent,"blob",digest));assert.equal(h(content),digest);const dest=join(pending,"blob",digest);assert(dest.length<=256);try{await writeFile(dest,content,{flag:"wx"})}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error}if(base!==null){const oldBytes=name===path?before:await readFile(join(parent,"base",base));assert.equal(h(oldBytes),base);const basePath=join(pending,"base",base);assert(basePath.length<=256);try{await writeFile(basePath,oldBytes,{flag:"wx"})}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error}}}
 const stageBytes=Buffer.from(JSON.stringify({version:1,id:"q1",lane:"agent",title:"Bind Flow browser acceptance to held published content",bases,deletes:[],blobs},null,2)+"\n");await writeFile(join(pending,"stage.json"),stageBytes,{flag:"wx"});await rename(pending,stage);console.log(JSON.stringify({stage:"q1",files:Object.keys(blobs).length,stageSha256:h(stageBytes),testBase:h(before),testAfter:h(after)}));
}catch(error){await rm(pending,{recursive:true,force:true});throw error}
