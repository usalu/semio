import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./mobile-candidate.json" with {type:"json"};
import {mobileCandidateCasesV1,mobileCandidateLimitV1} from "./mobile-candidate.ts";

test("the diagnostic matrix matches the independent SQLite cross product",()=>{
 const db=new Database(":memory:");
 try{
  const rows=db.query("select json_extract(p.value,'$.id') id,json_extract(p.value,'$.width') width,json_extract(p.value,'$.height') height,l.value language from json_each(?1) p cross join json_each(?2) l order by p.key,l.key").all(JSON.stringify(fixture.profiles),JSON.stringify(fixture.languages));
  expect(mobileCandidateCasesV1()).toEqual(rows);
  expect(mobileCandidateLimitV1).toContain("not evidence of physical touch");
 }finally{db.close()}
});

test("the diagnostic invokes the genuine first visit without acceptance publication", async()=>{
 const ts=await import("typescript"),source=await Bun.file(new URL("./flow-acceptance.ts",import.meta.url)).text(),tree=ts.createSourceFile("flow-acceptance.ts",source,ts.ScriptTarget.Latest,true);
 const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="diagnoseMobileCandidate");
 expect(owner).toBeDefined();
 const text=owner!.getText(tree);
 expect(text).toContain("readSitePromotionCandidateV1");
 expect(text).toContain("cases[fixture.firstVisit.case]");
 expect(text).toContain('new Flow(page, texts(language), "touch")');
 expect(text).toContain("touchPopulatedInsertion");
 const driver = tree.statements.find(node => ts.isClassDeclaration(node) && node.name?.text === "Flow");
 expect(driver?.getText(tree)).toContain('getByTestId("flow-touch-search")');
 expect(driver?.getText(tree)).toContain('getByRole("form", { name, exact: true }).locator("button[type=submit]").tap()');
 expect(text).toContain("watchSiteRequests");
 expect(text).toContain("watchPageErrors");
 expect(text).toContain("receiptHash() === receiptSha256");
 expect(text).not.toContain("writeRunnableProofV1");
 expect(text).not.toContain("accepted-candidate.json");
 const endings: string[] = [];
 const inspect = (node: import("typescript").Node) => {
  if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === "writeFile") {
   const [target, content] = node.arguments;
   if (target?.getText(tree) === 'reportPath + ".new"' && content &&
       ts.isBinaryExpression(content) && ts.isStringLiteral(content.right)) endings.push(content.right.text);
  }
  ts.forEachChild(node, inspect);
 };
 inspect(owner!);
 expect(endings).toHaveLength(2);
 const db = new Database(":memory:");
 try {
  const valid = db.query("SELECT json_valid(?1) AS valid");
  for (const ending of endings) {
   const report = JSON.stringify(fixture, null, 2) + ending;
   expect(valid.get(report)).toEqual({ valid: 1 });
   expect(JSON.parse(report)).toEqual(fixture);
  }
 } finally { db.close(); }
});
