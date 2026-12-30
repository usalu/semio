import { expect,test } from "bun:test";
import ts from "typescript";
import { readFileSync } from "node:fs";
import cases from "./joined-content.json";

for(const row of cases) test(row.source,()=>{
  const text=readFileSync(new URL(row.source,import.meta.url),"utf8");
  const source=ts.createSourceFile("frame.tsx",text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  let count=0;
  function check(node:ts.Node) {
    if(ts.isJsxElement(node) && row.containers.includes(node.openingElement.tagName.getText())) {
      count++;
      const entries=node.openingElement.tagName.getText()==="td"?node.children.filter(ts.isJsxElement).map(child=>child.openingElement):[node.openingElement];
      for(const entry of entries)expect(entry.getText()).not.toMatch(/\bgap-(?:[xy]-)?[1-9]/);
    }
    ts.forEachChild(node,check);
  }
  check(source);
  expect(count).toBeGreaterThan(0);
});
