import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-child-custody.json";

const names = ["readNativeStorageChildRetirementAllocationV1", "requireNativeStorageSettledChildRetirementV1"];
const moduleSource = ts.createSourceFile("storage.ts", readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true);

test.each(cases)("$case", row => {
 const functions = names.map(name => {
  const declaration = moduleSource.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
  if (!declaration) throw Error("Missing funded retirement custody function " + name);
  return declaration.getText(moduleSource).replace(/^export /u, "");
 });
 const owner = {}, enrollment = {}, request = {}, body = {}, parent = {};
 const allocation = Object.freeze({id: "original", kind: "compiler-state", child: request});
 const source = {allocation, phase: () => row.retired ? "retired" : "committed"};
 const scope = {source, enrollment, childRequest: request, used: row.used, childRetired: row.closed};
 const selection = new Map([[owner, scope]]);
 const ports = {
  allocationCleanups: selection,
  checkAcceptedPhysicalCleanupV1: () => {},
  requireArtifactDescriptorClosureV1: () => {},
  checkResourceLeaseControl: () => {},
  requireAcceptedPhysicalCleanupDescendantV1: (token: object, control: object) => {
   if (token !== enrollment || control !== body) throw Error("Foreign cleanup body");
  },
  requireNativeStorageChildCleanupV1: (token: object, held: object, child: object, backing: object) => {
   if (token !== owner || held !== enrollment || child !== request || backing !== parent || row.used || row.retired)
    throw Error("Foreign child custody");
   return request;
  },
 };
 const code = ts.transpileModule(functions.join("\n") + ";return [" + names.join(",") + "];", {
  compilerOptions: {target: ts.ScriptTarget.ES2022},
 }).outputText;
 const [read, finish] = new Function(...Object.keys(ports), code)(...Object.values(ports));
 using db = new Database(":memory:");
 const args = [row.operation, row.owner, row.request, row.enrollment, row.body, row.used, row.retired, row.closed];
 const reference = db.query("select ?2 and ?3 and ?4 and case when ?1 = 'read' then ?5 and not ?6 and not ?7 else ?6 and ?7 and ?8 end as allowed")
  .get(args[0]!, ...args.slice(1).map(Number)) as {allowed: number};
 expect(Boolean(reference.allowed)).toBe(row.allowed);
 const call = () => row.operation === "read"
  ? read(row.owner ? owner : {}, row.enrollment ? enrollment : {}, row.request ? request : {}, parent, row.body ? body : {})
  : finish(row.owner ? owner : {}, row.enrollment ? enrollment : {}, row.request ? request : {});
 if (!row.allowed) expect(call).toThrow();
 else expect(call()).toBe(row.operation === "read" ? allocation : undefined);
});
