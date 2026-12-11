import{expect,test}from"bun:test";
import ts from"typescript";
import{closureEntrySitesV1}from"../../🟦️.ts";

/** 🔭️ The sites the TypeScript parser finds in a source: the module paths of `new URL("<relative module>", import.meta.url)` and `join|resolve(import.meta.dir|dirname, "<literal>"...)`, and the number of computed calls of the same two forms. */
function parserSitesV1(text:string):Readonly<{literals:readonly string[];computed:number}>{
 const source=ts.createSourceFile("x.mjs",text,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS),literals:string[]=[],constants=new Map<string,string>();let computed=0;const module=/\.[cm]?[jt]sx?$/u;
 const collect=(node:ts.Node):void=>{if(ts.isVariableDeclaration(node)&&ts.isIdentifier(node.name)&&node.initializer&&ts.isStringLiteralLike(node.initializer))constants.set(node.name.text,node.initializer.text);ts.forEachChild(node,collect);};collect(source);
 const textOf=(node:ts.Expression):string|undefined=>ts.isStringLiteralLike(node)?node.text:ts.isIdentifier(node)?constants.get(node.text):undefined;
 const visit=(node:ts.Node):void=>{
  if(ts.isNewExpression(node)&&node.expression.getText()==="URL"&&node.arguments&&node.arguments.length>=2&&node.arguments[1]!.getText()==="import.meta.url"){const first=textOf(node.arguments[0]!);if(first!==undefined){if(/^\.\.?\//u.test(first)&&module.test(first))literals.push(first);}else computed++;}
  if(ts.isCallExpression(node)&&/^(?:path\.)?(?:join|resolve)$/u.test(node.expression.getText())&&node.arguments.length>1&&/^import\.meta\.(?:dir|dirname)$/u.test(node.arguments[0]!.getText())){const rest=node.arguments.slice(1);const parts=rest.map(textOf);if(parts.every(part=>part!==undefined)){const joined=parts.join("/");if(module.test(joined))literals.push(joined.startsWith(".")?joined:"./"+joined);}else computed++;}
  ts.forEachChild(node,visit);
 };
 visit(source);return{literals:literals.sort(),computed};
}
const cases:readonly Readonly<{id:string;source:string;literals:readonly string[];computed:number}>[]=[
 {id:"worker",source:'const w = new Worker(new URL("./👷️worker/🟦️.ts", import.meta.url), { type: "module" });',literals:["./👷️worker/🟦️.ts"],computed:0},
 {id:"spawn through fileURLToPath",source:'spawn(process.execPath, [fileURLToPath(new URL("../🧒️child/🟨️.mjs",import.meta.url))]);',literals:["../🧒️child/🟨️.mjs"],computed:0},
 {id:"fork of a joined directory path",source:'fork(join(import.meta.dir, "🏃️runner", "🟦️.ts"));',literals:["./🏃️runner/🟦️.ts"],computed:0},
 {id:"resolve with dirname and parent segment",source:'const entry = resolve(import.meta.dirname, "..", "🟦️.ts");',literals:["../🟦️.ts"],computed:0},
 {id:"constant bound entry",source:'const ENTRY = "./📜️script.ts";\nconst url = new URL(ENTRY, import.meta.url);',literals:["./📜️script.ts"],computed:0},
 {id:"data files are no entries",source:'const a = new URL("./🧬️schema/🔣️.json", import.meta.url), b = new URL("../x.wasm", import.meta.url), c = join(import.meta.dir, "🔣️.json");',literals:[],computed:0},
 {id:"other bases are no entries",source:'const a = new URL("./x.mjs", "file:///elsewhere/"), b = new URL("https://example.org/x.mjs", import.meta.url);',literals:[],computed:0},
 {id:"comments and strings hold no site",source:'// new URL("./commented.mjs", import.meta.url)\n/* join(import.meta.dir, "also.ts") */\nconst text = "new URL(\\"./quoted.mjs\\", import.meta.url)";',literals:[],computed:0},
 {id:"computed sites are listed",source:'const a = new URL(name, import.meta.url), b = new URL(`./${kind}/🟦️.ts`, import.meta.url), c = join(import.meta.dir, role, "🟦️.ts");',literals:[],computed:3},
 {id:"a regular expression does not hide a site",source:'const quote = /["\']/u;\nconst w = new Worker(new URL("./👷️after/🟨️.mjs", import.meta.url));',literals:["./👷️after/🟨️.mjs"],computed:0},
 {id:"a template without substitution is a literal",source:"const w = new Worker(new URL(`./🧵️thread/🟦️.ts`, import.meta.url));",literals:["./🧵️thread/🟦️.ts"],computed:0},
];

/** 🧪️ The entry-site extractor finds exactly the literal entries and computed calls the TypeScript parser finds. */
test("entry sites equal the TypeScript parser on every fixture",()=>{
 for(const row of cases){
  const found=closureEntrySitesV1("x.mjs",row.source),literals=found.filter(site=>site.specifier!==null).map(site=>site.specifier!).sort(),computed=found.filter(site=>site.specifier===null).length,parsed=parserSitesV1(row.source);
  expect(parsed.literals,row.id+" (parser)").toEqual([...row.literals].sort());expect(parsed.computed,row.id+" (parser)").toBe(row.computed);
  expect(literals,row.id).toEqual([...row.literals].sort());expect(computed,row.id).toBe(row.computed);
 }
});

/** 🧪️ A file that never mentions `import.meta` has no entry site, and a site carries its line for the refusal text. */
test("entry sites name their line and a file without import.meta has none",()=>{
 expect(closureEntrySitesV1("x.mjs","const w = new Worker(\"./y.mjs\");")).toEqual([]);
 const rows=closureEntrySitesV1("x.mjs","\n\nconst w = new Worker(new URL(\"./👷️w/🟨️.mjs\", import.meta.url));\nnew URL(name, import.meta.url);");
 expect(rows.map(row=>[row.form,row.specifier,row.line])).toEqual([["url","./👷️w/🟨️.mjs",3],["url",null,4]]);
});
