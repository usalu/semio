import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./history-acceptance.cases.json" with {type:"json"};
import {createProgramHistoryStoreV1,programHistoryKeyV1,programHistoryProjectionsAfterPatchV1} from "../🪟️spawned-program/🟦️.ts";
import {EMPTY_SHELL_HISTORY_PROJECTION_V1,historyPatchShouldApplyV1,shellHistoryProjectionAfterPatchV1} from "../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";

test("history callback reports actual synchronous store acceptance",()=>{
 const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("core.ts",source,ts.ScriptTarget.Latest,true);let callback:ts.Expression|undefined;
 const visit=(node:ts.Node):void=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="applyHistoryPatch"&&node.initializer&&ts.isCallExpression(node.initializer))callback=node.initializer.arguments[0];ts.forEachChild(node,visit);};visit(tree);if(!callback)throw Error("History callback missing");
 const code=ts.transpileModule("return ("+callback.getText(tree)+");",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;using db=new Database(":memory:");
 for(const row of cases){const historyStore=createProgramHistoryStoreV1<typeof EMPTY_SHELL_HISTORY_PROJECTION_V1>(),sessionRef={current:null},historyOrderByProgramRef={current:new Map()},historyOrderRef={current:0},localHistoryOrderRef={current:0},focusedExampleProgramRef={current:""};
 const names={programHistoryKeyV1,sessionRef,historyStore,programHistoryProjectionsAfterPatchV1,EMPTY_SHELL_HISTORY_PROJECTION_V1,historyPatchShouldApplyV1,historyOrderByProgramRef,historyOrderRef,localHistoryOrderRef,shellHistoryProjectionAfterPatchV1,focusedExampleProgramRef};
 const apply=new Function(...Object.keys(names),code)(...Object.values(names));const result=apply(row.patch??undefined,row.replace,row.owner?{pluginId:"plugin",instanceId:1}:undefined);
 const oracle=(db.query("select (?1 and ?2 and (?3 or ?4>0)) as accepted").get(Number(row.owner),Number(!!row.patch),Number(row.replace),row.patch?.cursor??0) as {accepted:number}).accepted;
 expect(result,row.name).toBe(Boolean(oracle));expect(result,row.name).toBe(row.accepted);expect(historyStore.get()["plugin#1"]?.cursor??0,row.name).toBe(row.cursor);
 }
});
