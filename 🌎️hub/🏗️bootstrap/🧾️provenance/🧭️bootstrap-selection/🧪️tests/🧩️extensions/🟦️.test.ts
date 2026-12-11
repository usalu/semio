import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema.json" with {type:"json"};

test("trusted extension closure follows selected owners with independent SQLite oracle",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("selection.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="trustedBootstrapExpandExtensionRowsV1");
 if(!fn)throw Error("production extension closure missing");
 const code=ts.transpileModule(fn.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 const expand=new Function(code+";return trustedBootstrapExpandExtensionRowsV1;")();
 const roleFn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="trustedBootstrapValidatePackageRoleV1");if(!roleFn)throw Error("production role validation missing");
 const roleCode=ts.transpileModule(roleFn.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 const validateRole=new Function(roleCode+";return trustedBootstrapValidatePackageRoleV1;")();
 const selected=expand([{pluginId:"sourcing",cargoPackage:"root",componentPackageId:"semio:sourcing",outputName:"root.wasm",linkedCodecRegistry:null,opensDocuments:true}],fixture.cases[0]!.rows);
 for(const row of selected.slice(1)){expect(()=>validateRole(row,"extension",[{pluginId:"sourcing"}])).not.toThrow();expect(()=>validateRole(row,"plugin",[{pluginId:"sourcing"}])).toThrow();expect(()=>validateRole(row,"extension",[{pluginId:"other"}])).toThrow();}
 expect(()=>expand(selected.slice(0,1),[fixture.cases[0]!.rows[0],fixture.cases[0]!.rows[0]])).toThrow();
 const registry=JSON.parse(readFileSync(new URL("../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json",import.meta.url),"utf8"));
 expect(expand(selected.slice(0,1),registry).map((row:any)=>row.pluginId)).toEqual(fixture.cases[0]!.expected);
 const db=new Database(":memory:");try{for(const row of fixture.cases){const roots=row.roots.map(pluginId=>({pluginId,cargoPackage:pluginId,componentPackageId:pluginId,outputName:pluginId+".wasm",linkedCodecRegistry:null,opensDocuments:true}));const actual=expand(roots,row.rows).map((value:any)=>value.pluginId);const expected=db.query("select json_group_array(value) from (select value, key from json_each(?) union all select json_extract(value,'$.pluginId'), 1000 + key from json_each(?) where json_extract(value,'$.extends') in (select value from json_each(?)) order by key)").values(JSON.stringify(row.roots),JSON.stringify(row.rows),JSON.stringify(row.roots))[0] as [string];expect(JSON.parse(expected[0])).toEqual(row.expected);expect(actual).toEqual(row.expected);}}finally{db.close();}
});
