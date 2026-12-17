import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";
import rows from "./descriptor-scheduler.json" with {type:"json"};
test("only verified descriptor custody selects the admitted host scheduler",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("native.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="descriptorEmitterHostSchedulerV1");if(!node)throw Error("missing selection");const code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return descriptorEmitterHostSchedulerV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,select=new Function("resolve",code)(resolve),db=new Database(":memory:");try{for(const row of rows){const oracle=db.query("select ?1='descriptor-emitter' and ?2=1 and ?3=?4 and ?5<>?4 ok").get(row.producer,Number(row.verified),row.code,row.workspace,row.source) as {ok:number};expect(select(row.workspace,row.source,row.producer,row.verified,row.code),row.name).toBe(Boolean(oracle.ok));expect(Boolean(oracle.ok)).toBe(row.host);}}finally{db.close();}
});

test("host tool exception does not relax held emitter compilation",()=>{const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),verify=source.indexOf("lanePath=descriptorEmitterLaneManifestV1"),choice=source.indexOf("const hostScheduler=descriptorEmitterHostSchedulerV1"),scheduler=source.indexOf("hostScheduler?root:schedulerSourceRootV1",choice),compile=source.indexOf("law=snapshotOnlyLawV1(root,options)",scheduler),guard=source.indexOf("requireSnapshotOnlyRootsV1(law,{\"preparation-root\"",compile);expect(verify).toBeGreaterThan(0);expect(choice).toBeGreaterThan(verify);expect(scheduler).toBeGreaterThan(choice);expect(compile).toBeGreaterThan(scheduler);expect(guard).toBeGreaterThan(compile);});
