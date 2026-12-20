import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {AsyncLocalStorage} from "node:async_hooks";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./adopted-writer.json" with {type:"json"};

test("production Cargo input ports choose the exact adopted writer and refuse foreign custody",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("driver.ts",source,ts.ScriptTarget.Latest,true);let declaration:ts.VariableStatement|undefined;const visit=(node:ts.Node)=>{if(ts.isVariableStatement(node)&&node.declarationList.declarations.some(row=>row.name.getText(tree)==="inputPorts"))declaration=node;node.forEachChild(visit);};visit(tree);if(!declaration)throw Error("Actual component input ports required");
 const code=ts.transpileModule(declaration.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,activeWriter=new AsyncLocalStorage<Function>(),store={storage:{}},foreign={},phase={},events:string[]=[];
 const scope={activeWriter,store,withRepositoryCargoInputsV1:async()=>{events.push("cold-input");},withAdoptedRepositoryCargoInputsV1:async()=>{events.push("adopted-input");},withCompilerWorkspaceSharedWriteV1:async(_storage:unknown,_directory:unknown,control:unknown,body:Function)=>{events.push("cold-writer");return body(control);}};
 const ports=Function(...Object.keys(scope),code+";return inputPorts;")(...Object.values(scope)),db=new Database(":memory:");
 try{db.exec("create table expected(name text,trace text)");for(const row of fixture.cases)db.query("insert into expected values (?,?)").run(row.name,row.expected);for(const row of fixture.cases){events.length=0;const work=async()=>{await ports.withRepositoryCargoInputsV1({},async()=>{});try{await ports.withCompilerWorkspaceSharedWriteV1(row.foreign?foreign:store.storage,"lease",phase,async(control:unknown)=>expect(control).toBe(phase),row.operation);}catch{events.push("refused");}};if(row.held)await activeWriter.run(async(control:unknown,body:Function)=>{events.push("borrow");return body(control);},work);else await work();const expected=(db.query("select trace from expected where name=?").get(row.name) as {trace:string}).trace;expect(events.join(",")).toBe(expected);}}
 finally{db.close();}
});
