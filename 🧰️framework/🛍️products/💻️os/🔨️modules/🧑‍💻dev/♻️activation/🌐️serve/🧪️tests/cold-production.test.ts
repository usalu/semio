import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {allowServeProductionV1} from "../🟦️.ts";
import rows from "./cold-production.json" with {type:"json"};
test("cold retained and existing-only serves never start producers",()=>{const db=new Database(":memory:");try{for(const row of rows){const oracle=Boolean((db.query("select not ?1 and not ?2 as allowed").get(row.existing,row.cold) as {allowed:number}).allowed);expect(row.allow).toBe(oracle);expect(allowServeProductionV1(row.existing,row.cold)).toBe(oracle)}}finally{db.close()}});

test("cold guard is connected to both Vite and support fallback",()=>{const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("serve.ts",source,ts.ScriptTarget.Latest,true);let vite=false,support=false;function visit(node:ts.Node){if(ts.isPropertyAssignment(node)&&node.name.getText(tree)==="artifactProducers"&&ts.isConditionalExpression(node.initializer))vite=node.initializer.condition.getText(tree)==="allowServeProductionV1(existingOnly,successor!==undefined)"&&node.initializer.whenFalse.getText(tree)==="[]";if(ts.isIfStatement(node)&&node.thenStatement.getText(tree).includes("SupportScript"))support=node.thenStatement.getText(tree).includes("allowServeProductionV1(false,successor!==undefined)");ts.forEachChild(node,visit)}visit(tree);expect(vite).toBe(true);expect(support).toBe(true)});

test("successor identity comes from the held receiver and is acknowledged after live checks",()=>{const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");expect(source).toContain("receivedPlaygroundSuccessorV1(this.invocation,held)");expect(source).toContain("successor?.identity.owner??currentAgentSessionV1().id");expect(source).toContain("successor?.identity.port??");expect(source).toContain("requireReceivedPlaygroundCutControlV1(this.invocation,received!.cut,received!.control)");expect(source).toContain("readServeInstanceLeaseV1(layout)");expect(source).toContain("acknowledgeBrowserSuccessorV1(successor.offer,successor.identity,received!.control.signal,recheck)");});
