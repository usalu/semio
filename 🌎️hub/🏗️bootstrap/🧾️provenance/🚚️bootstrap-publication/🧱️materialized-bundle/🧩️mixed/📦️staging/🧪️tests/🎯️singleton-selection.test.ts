import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./🔣️singleton-selection.json" with {type:"json"};

test("held singleton roster is the exact requested identity set",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("staging.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="assertExactSingletonSelectionV1");
 expect(fn).toBeDefined();if(!fn)throw Error("Actual singleton selection validator required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText.replaceAll("export ",""),run=new Function(code+";return assertExactSingletonSelectionV1;")(),db=new Database(":memory:");
 try{for(const row of fixture.cases){const expected=JSON.stringify(row.expected),actual=JSON.stringify(row.actual),oracle=Boolean(db.query("SELECT json_array_length(?1)=json_array_length(?2) AND (SELECT count(DISTINCT json_extract(value,'$.pluginId')) FROM json_each(?1))=json_array_length(?1) AND (SELECT count(DISTINCT json_extract(value,'$.pluginId')) FROM json_each(?2))=json_array_length(?2) AND NOT EXISTS(SELECT 1 FROM json_each(?1) e WHERE NOT EXISTS(SELECT 1 FROM json_each(?2) a WHERE json_extract(e.value,'$.pluginId')=json_extract(a.value,'$.pluginId') AND json_extract(e.value,'$.packageId')=json_extract(a.value,'$.packageId') AND json_extract(e.value,'$.version')=json_extract(a.value,'$.version'))) ").values(expected,actual)[0]![0]);expect(oracle,row.id).toBe(row.accepted);if(row.accepted)expect(()=>run(row.actual,row.expected),row.id).not.toThrow();else expect(()=>run(row.actual,row.expected),row.id).toThrow();}}finally{db.close();}
});
