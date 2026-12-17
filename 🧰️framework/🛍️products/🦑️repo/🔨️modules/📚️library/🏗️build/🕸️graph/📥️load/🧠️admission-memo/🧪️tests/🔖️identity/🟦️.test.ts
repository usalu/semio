import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./🔣️.json";
import schema from "./schema.json";
import ts from "typescript";
import {readFileSync} from "node:fs";
const source=readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("loader.ts",source,ts.ScriptTarget.Latest,true);let guard:ts.IfStatement|undefined;const visit=(node:ts.Node)=>{if(ts.isIfStatement(node)&&node.thenStatement.getText(ast).includes("published=await writeAdmissionMemoV1("))guard=node;ts.forEachChild(node,visit)};visit(ast);if(!guard)throw Error("Actual memo publication guard required");const text=ts.transpileModule(`function eligible(remembered,selected,scope,captured,followUp){return Boolean(${guard.expression.getText(ast)})};return eligible;`,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;const eligible=new Function(text)();

test("stale admission is republished even when its admission value is unchanged",()=>{expect(new Ajv().validate(schema,rows)).toBe(true);using db=new Database(":memory:");for(const row of rows){const oracle=db.query("select not ?1 and ?2 and ?3 and ?4 and not ?5 as publish").get(+row.remembered,+row.selected,+row.scope,+row.captured,+row.followUp) as {publish:number};expect(eligible(row.remembered?{}:undefined,row.selected,row.scope?"scope":undefined,row.captured?{}:undefined,row.followUp),row.name).toBe(row.publish);expect(Boolean(oracle.publish),row.name).toBe(row.publish);}});

test("real graph owner drops stale memo and routes captures to paid publication",async()=>{const drop=source.indexOf("if(remembered===undefined)lent=undefined;"),discovery=source.indexOf("report.begin(\"scoped-discovery\""),guard=source.indexOf("if(remembered===undefined&&selected&&scope&&captured!==undefined&&!followUp)"),write=source.indexOf("published=await writeAdmissionMemoV1(");expect(drop).toBeGreaterThan(0);expect(drop).toBeLessThan(discovery);expect(discovery).toBeLessThan(guard);expect(guard).toBeLessThan(write);expect(source).not.toContain("admissionIdentityV1");});
