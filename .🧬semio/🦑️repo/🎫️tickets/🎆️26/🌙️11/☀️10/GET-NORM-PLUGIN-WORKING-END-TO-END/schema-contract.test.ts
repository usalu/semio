import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import cases from "./schema-contract-cases.json" with {type:"json"};
import testSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json" with {type:"json"};
import sealSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧬️schema/🔣️.json" with {type:"json"};

test("schema contracts match the authored role and subtree cases",async()=>{
 const sidecar="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts";
 const tree=ts.createSourceFile(sidecar,await Bun.file(sidecar).text(),ts.ScriptTarget.Latest,true);
 const statement=tree.statements.find(s=>ts.isVariableStatement(s)&&s.declarationList.declarations.some(d=>d.name.getText(tree)==="SIDECAR_PROBED_MODULES_V1"));
 if(!statement)throw Error("Actual sidecar role map missing");
 const declaration=statement.declarationList.declarations.find(d=>d.name.getText(tree)==="SIDECAR_PROBED_MODULES_V1")!;
 const code=ts.transpileModule(`const value=${declaration.initializer!.getText(tree)};`,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const actual=new Function(`${code};return value`)();
 const validate=new Ajv().compile({const:cases.roles});
 expect(validate(actual)).toBe(true);
 expect(sealSchema.definitions.SealRolesPolicy.const.roles).toEqual(actual);
 expect(testSchema.definitions.Subtree.const.option).toBe(cases.option);
 expect(new Ajv().validate({type:"object",required:["maximumEntries","maximumDirectories","maximumClassificationBytes"],properties:{maximumEntries:{type:"integer",minimum:1},maximumDirectories:{type:"integer",minimum:1},maximumClassificationBytes:{type:"integer",minimum:1}}},testSchema.definitions.Subtree.const)).toBe(true);
});
