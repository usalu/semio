import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./connected-pdf-catalog.json";
import { connectedPdfFactoryGroupsV1, withConnectedCatalogV1 } from "./connected-pdf-catalog.ts";

test("fresh catalog publishes through its retained owner before the journey", async () => {
 const db = new Database(":memory:");
 try {
  db.exec("create table events(case_id text,position integer,event text)");
  for (const row of vectors.cases) {
   const events: string[] = [], failure = Error(row.id), host = {}, phase = {}, selection = ["pdf"], receipt = {};
   const publish = async (label: string) => { events.push(label); if (row.rejectPublication) throw failure; };
   const ports = {
    live: async (h: unknown, p: unknown, s: unknown, body: (r: unknown, p: unknown) => Promise<string>) => { expect([h,p,s]).toEqual([host,phase,selection]); events.push("live"); return body(receipt,phase); },
    mixed: async (h: unknown, p: unknown, s: unknown, body: (p: unknown) => Promise<string>) => { expect([h,p,s]).toEqual([host,phase,selection]); events.push("mixed"); await publish("publish-mixed"); return body(phase); },
    publishLive: async (h: unknown, p: unknown, r: unknown) => { expect([h,p,r]).toEqual([host,phase,receipt]); await publish("publish-live"); },
   };
   const result = withConnectedCatalogV1(row.fresh,host,phase,selection,ports,async actual => { expect(actual).toBe(phase); events.push("journey"); return "done"; });
   if (row.rejectPublication) await expect(result).rejects.toBe(failure); else expect(await result).toBe("done");
   events.forEach((event,position) => db.query("insert into events values (?,?,?)").run(row.id,position,event));
   expect(db.query("select event from events where case_id=? order by position").all(row.id).map((value: any) => value.event)).toEqual(row.events);
  }
 } finally { db.close(); }
});

test("the fresh entry selects the retained route and the ordinary entry defaults to live", async () => {
 const ts = await import("typescript");
 const { readFileSync } = await import("node:fs");
 const source = ts.createSourceFile("owner.ts", readFileSync(new URL("./connected-pdf-owner.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true);
 const db = new Database(":memory:");
 try {
  db.exec("create table calls(callee text,arguments text)");
  const visit = (node: import("typescript").Node) => {
   if (ts.isCallExpression(node)) db.query("insert into calls values (?,?)").run(node.expression.getText(source), JSON.stringify(node.arguments.map(arg => arg.getText(source))));
   ts.forEachChild(node, visit);
  };
  visit(source);
  const fresh = db.query("select arguments from calls where callee='super.run'").get() as { arguments: string };
  expect(JSON.parse(fresh.arguments)).toEqual(["args", "source", "true"]);
  const route = db.query("select arguments from calls where callee='withConnectedCatalogV1'").get() as { arguments: string };
  expect(JSON.parse(route.arguments)[0]).toBe("freshCatalog");
  const owner = source.statements.find(node => ts.isClassDeclaration(node) && node.name?.text === "ConnectedPdfOwner");
  if (!owner || !ts.isClassDeclaration(owner)) throw Error("Connected owner absent");
  const run = owner.members.find(node => ts.isMethodDeclaration(node) && node.name.getText(source) === "run");
  if (!run || !ts.isMethodDeclaration(run)) throw Error("Connected run absent");
  expect(run.parameters[2]?.initializer?.getText(source)).toBe("false");
 } finally { db.close(); }
});

test("held roster selects the PDF group and rejects its absence", () => {
 const selection = [{pluginId:"stdio"},{pluginId:"stdio-pdf"},{pluginId:"gis"},{pluginId:"space"}];
 expect(connectedPdfFactoryGroupsV1(selection, ids => { expect([...ids]).toEqual(selection.map(row => row.pluginId)); return [{plugin:"stdio-pdf"}]; })).toEqual(["stdio-pdf"]);
 expect(() => connectedPdfFactoryGroupsV1(selection, () => [])).toThrow("Held source must declare the PDF factory group");
});
