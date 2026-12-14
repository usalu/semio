import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,lstatSync,readFileSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {join,resolve,relative,sep} from "node:path";
import ts from "typescript";
import rows from "./🔣️.json" with {type:"json"};

test("prior output is a physical compare witness, not a recipe input",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("composition.ts",source,ts.ScriptTarget.Latest,true);let declaration:ts.VariableStatement|undefined;
 const visit=(node:ts.Node)=>{if(ts.isVariableStatement(node)&&node.declarationList.declarations.some(d=>d.name.getText(tree)==="publish"))declaration=node;ts.forEachChild(node,visit);};visit(tree);expect(declaration).toBeDefined();
 const text=ts.transpileModule(declaration!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText,base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("test artifact directory required");const hubRoot=mkdtempSync(join(base,"stdio-cas-")),db=new Database(":memory:");
 try{for(const r of rows){const file=join(hubRoot,"out"),outputs=new Map(),observed:string[]=[];writeFileSync(file,r.previous);const physical=(root:string,path:string)=>{const p=resolve(root,path);if(!lstatSync(p).isFile())throw Error("physical");return p;},read=(root:string,path:string)=>{observed.push(path);return readFileSync(physical(root,path),"utf8");};const publish=new Function("excludedOwner","publishingOwner","allowed","hubRoot","outputs","resolve","relative","sep","existsSync","lstatSync","read","readFileSync","physical",text+";return publish")(undefined,undefined,undefined,hubRoot,outputs,resolve,relative,sep,existsSync,lstatSync,read,readFileSync,physical);publish("out",r.next);const witness=outputs.get(file) as {previous:string;next:string},oracle=db.query("SELECT ?1 AS previous, ?2 AS next, ?1<>?2 AS changes").get(r.previous,r.next) as {previous:string;next:string;changes:number};expect(witness).toEqual({previous:oracle.previous,next:oracle.next});expect(observed).toEqual([]);expect(Boolean(oracle.changes)).toBe(r.previous!==r.next);}}
 finally{db.close();rmSync(hubRoot,{recursive:true,force:true});}
});
