import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {createHash} from "node:crypto";
import ts from "typescript";
import {bindBuildCommandV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📤️arguments/🟨️.mjs";

const root=process.cwd(),stage=join(import.meta.dirname,"🗑️generated","q2"),manifest=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8"));
const get=(suffix:string)=>{const matches=Object.entries(manifest.blobs as Record<string,string>).filter(([path])=>path.endsWith(suffix));expect(matches).toHaveLength(1);const [path,digest]=matches[0]!,bytes=readFileSync(join(stage,"blob",digest));expect(createHash("sha256").update(bytes).digest("hex")).toBe(digest);return {path,text:bytes.toString()}};

test("declared held acceptance command resolves to registered owner and complete inputs",()=>{
 const projectEntry=get("browser-package/📦️packages/🦀️rust/📋️project.json"),project=JSON.parse(projectEntry.text),target=project.targets["test-browser-acceptance"],script=get("browser-package/📦️packages/🦀️rust/📜️script.ts");
 expect(target.executor).toBe("repo:script");expect(target.cache).toBe(false);expect(target.outputs).toEqual([]);
 const bound=bindBuildCommandV1(target.options.command,root,target.options.cwd,project.root,[]);expect(bound.script).toBe(resolve(root,script.path));
 for(const name of ["preview-generated","test-browser","test-browser-clock"])for(const input of project.targets[name].inputs)expect(target.inputs).toContain(input);
 const tree=ts.createSourceFile(script.path,script.text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);let registered=false;
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)&&node.expression.name.text==="register"&&node.arguments[0]&&ts.isStringLiteral(node.arguments[0])&&node.arguments[0].text==="test-browser-acceptance")registered=node.arguments[1]?.getText(tree)==="BrowserAcceptanceScript";ts.forEachChild(node,visit)};visit(tree);expect(registered).toBe(true);
});

test("producer receipt switch has an exact schema and is release-only",()=>{
 const schema=JSON.parse(get("browser-tools/🧬️schema/🧾️receipt.json").text),tools=get("browser-tools/🟦️.ts").text;
 expect(schema.const).toEqual(["flow-browser","--receipt"]);expect(tools).toContain('validateJsonSchemaSubset(receiptSchema,args).length');expect(tools).toContain('mode!=="release"||collector');expect(tools).toContain("requirePublishedArtifactGenerationV1(proof,invocation)");expect(tools).toContain("flowPublishedContentReceiptV1(actual.owner,actual.files)");
});
