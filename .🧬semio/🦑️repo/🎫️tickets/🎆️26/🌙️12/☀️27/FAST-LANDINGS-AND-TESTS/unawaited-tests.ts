/** ⏳️ Tests that create a promise nobody waits for, told by the TypeScript checker (a type with `then`), not by text.
 *
 * usage: node --max-old-space-size=12288 unawaited-tests.ts [<folder>...]   (default: 🧰️framework)
 *
 * certain: an assertion on the promise itself that every promise satisfies, so it can never fail.
 * possible: a promise a test leaves alone (a plain statement), and `.resolves`/`.rejects` without `await` in a Vitest file
 * (Bun waits for those itself, and for an async function given to `toThrow`, so neither counts there).
 */
import {execFileSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

const here=dirname(fileURLToPath(import.meta.url)),root=here.slice(0,here.indexOf("/.🧬semio/"));
const ts=createRequire(join(root,"package.json"))("typescript");
const folders=process.argv.slice(2).length?process.argv.slice(2):["🧰️framework"];
const files=execFileSync("git",["-c","core.quotepath=off","ls-files","-co","--exclude-standard","--",...folders.flatMap(folder=>[folder+"/*.ts",folder+"/*.tsx"])],{cwd:root,encoding:"utf8",maxBuffer:1<<28}).split("\n")
 .filter(file=>file&&!file.endsWith(".d.ts")&&(file.includes("/🧪️tests/")||/\.(test|spec)\.tsx?$/u.test(file))&&!file.includes("node_modules")&&!file.includes("🗑️")).map(file=>join(root,file))
 .filter(file=>existsSync(file)&&/\bexpect\(|\bassert\b|\b(test|it)\(|TestV1\(|LawV1\(/u.test(readFileSync(file,"utf8")));
type Row={level:"certain"|"possible";file:string;line:number;what:string};
const started=Date.now(),say=(line:string)=>console.error(`[${((Date.now()-started)/1000).toFixed(0)} s] ${line}`);
say(`${files.length} test files`);
const rows:Row[]=[],batch=500,wanted=new Set(files);
for(let at=0;at<files.length;at+=batch){
const program=ts.createProgram(files.slice(at,at+batch),{noEmit:true,allowImportingTsExtensions:true,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,target:ts.ScriptTarget.ESNext,skipLibCheck:true,resolveJsonModule:true,jsx:ts.JsxEmit.ReactJSX,strict:true,types:["bun-types","node"],typeRoots:[join(root,"node_modules"),join(root,"node_modules/@types")]});
const checker=program.getTypeChecker(),part=new Set(files.slice(at,at+batch));

const thenable=(node:any):boolean=>{const type=checker.getTypeAtLocation(node);if(type.flags&(ts.TypeFlags.Any|ts.TypeFlags.Unknown))return false;const parts=type.isUnion()?type.types:[type];return parts.every((part:any)=>checker.getPropertyOfType(part,"then")!==undefined);};
const ALWAYS=new Set(["toBeDefined","toBeTruthy","toBeObject"]),NEVER_NEGATED=new Set(["toBeUndefined","toBeNull","toBeFalsy","toBe","toEqual","toStrictEqual"]);
for(const source of program.getSourceFiles()){
 if(!wanted.has(source.fileName)||!part.has(source.fileName))continue;
 const vitest=/from\s*["']vitest["']/u.test(source.text),testFile=/from\s*["'](bun:test|vitest|node:test)["']|\b(test|it|register\w*TestV1|register\w*LawV1)\(/u.test(source.text);
 if(!testFile)continue;
 const add=(level:Row["level"],node:any,what:string)=>rows.push({level,file:source.fileName.slice(root.length+1),line:source.getLineAndCharacterOfPosition(node.getStart()).line+1,what:what+": "+node.getText().replace(/\s+/gu," ").slice(0,140)});
 const visit=(node:any):void=>{
  if(ts.isCallExpression(node)){
   const callee=node.expression.getText();
   if((callee==="assert"||callee==="assert.ok")&&node.arguments[0]&&thenable(node.arguments[0]))add("certain",node,"assert on a promise");
   if(callee==="expect"&&node.arguments[0]){
    let at:any=node,negated=false,settling=false,matcher:string|undefined,outer:any=node;
    while(at.parent&&ts.isPropertyAccessExpression(at.parent)&&at.parent.expression===at){const name=at.parent.name.text;if(name==="not")negated=true;else if(name==="resolves"||name==="rejects")settling=true;else matcher=name;at=at.parent;if(at.parent&&ts.isCallExpression(at.parent)&&at.parent.expression===at){outer=at.parent;break;}}
    if(!settling&&matcher&&thenable(node.arguments[0])&&(negated?NEVER_NEGATED.has(matcher):ALWAYS.has(matcher)))add("certain",outer,"matcher on the promise itself");
    if(settling&&vitest&&ts.isExpressionStatement(outer.parent))add("possible",outer,"unawaited resolves/rejects in Vitest");
   }
  }
  if(ts.isExpressionStatement(node)&&ts.isCallExpression(node.expression)&&!node.expression.getText().startsWith("expect(")&&thenable(node.expression)){
   let body:any=node.parent;while(body&&!ts.isFunctionLike(body))body=body.parent;
   const registered=body&&body.parent&&ts.isCallExpression(body.parent)&&/^(test|it|test\.\w+|it\.\w+)\b|TestV1$|LawV1$/u.test(body.parent.expression.getText());
   const handled=/\.(catch|then)\b[^;]*$/u.test(node.expression.expression.getText())&&/catch|finally/u.test(node.expression.getText().slice(-200));
   const inAsyncBody=body&&body.modifiers?.some((m:any)=>m.kind===ts.SyntaxKind.AsyncKeyword);
   if(!handled&&(registered||inAsyncBody))add("possible",node,registered?"promise left alone in a test body":"promise left alone in an async function of a test file");
  }
  ts.forEachChild(node,visit);
 };
 visit(source);
}
say(`${Math.min(at+batch,files.length)}/${files.length}, ${rows.length} rows`);
console.log(JSON.stringify(rows.splice(0)));
}
