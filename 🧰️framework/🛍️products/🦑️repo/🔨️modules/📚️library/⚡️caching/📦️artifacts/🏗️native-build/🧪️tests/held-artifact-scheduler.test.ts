import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";
import rows from "./held-artifact-scheduler.json" with {type:"json"};
test("only an issued artifact cut selects the admitted host scheduler",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("native.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="heldArtifactHostSchedulerV1");if(!node)throw Error("missing selection");const code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return heldArtifactHostSchedulerV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,select=new Function("resolve",code)(resolve),db=new Database(":memory:");try{for(const row of rows){const oracle=db.query("select ?1='artifact' and ?2=1 and ?3=?4 and ?5<>?4 ok").get(row.producer,Number(row.verified),row.code,row.workspace,row.source) as {ok:number};expect(select(row.workspace,row.source,row.producer,row.verified,row.code),row.name).toBe(Boolean(oracle.ok));expect(Boolean(oracle.ok)).toBe(row.host);}}finally{db.close();}
});
test("held artifact verifies custody before scheduler and preserves compiler law",()=>{const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),verify=source.indexOf("requireOwnedPlaygroundSourceCutControlV1(options.invocation,options.artifactSourceCut,options.control)"),choice=source.indexOf("heldArtifactHostSchedulerV1(root,source",verify),scheduler=source.indexOf("hostScheduler?root:schedulerSourceRootV1",choice),guard=source.indexOf("requireSnapshotOnlyRootsV1(law,{\"preparation-root\"",scheduler);expect(verify).toBeGreaterThan(0);expect(choice).toBeGreaterThan(verify);expect(scheduler).toBeGreaterThan(choice);expect(guard).toBeGreaterThan(scheduler);});
