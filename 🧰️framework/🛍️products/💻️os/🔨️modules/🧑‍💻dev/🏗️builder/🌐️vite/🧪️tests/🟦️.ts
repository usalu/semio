import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { playgroundSessionOutputPath, playgroundSessionViteAlias } from "../../../♻️activation/🟦️.ts";
import siteSessions from "./🏠️local-site-session.json" with { type: "json" };
import ts from "typescript";
import fixtures from "./🔣️.json";

test("playground activation does not prefetch missing components", () => {
  const url = new URL("../📦️release.ts", import.meta.url);
  const tree = ts.createSourceFile(url.pathname, readFileSync(url, "utf8"), ts.ScriptTarget.Latest, true);
  const values: string[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.getText(tree) === "options.activationVitePlugin!") {
      const options = node.arguments[0];
      if (options && ts.isObjectLiteralExpression(options)) {
        for (const property of options.properties) if (ts.isPropertyAssignment(property) && property.name.getText(tree) === "prefetchMissingComponents") values.push(property.initializer.getText(tree));
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(tree);
  expect(values).toHaveLength(1);
  for (const fixture of fixtures) expect(Function("hostPlayground", "return (" + values[0] + ")")(fixture.hostPlayground)).toBe(fixture.prefetch);
});

import facetCases from "./📸️engine-facet.json" with {type:"json"};
import {frameworkOsEngineDeliveriesV1} from "../📥️artifacts/🕸️engines/🟦️.ts";
test("actual Vite delivery selection honors only the received GIS facet",()=>{const url=new URL("../📦️release.ts",import.meta.url),tree=ts.createSourceFile(url.pathname,readFileSync(url,"utf8"),ts.ScriptTarget.Latest,true);let expression="";const visit=(node:ts.Node):void=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="engineDeliveries"&&node.initializer)expression=node.initializer.getText(tree);ts.forEachChild(node,visit);};visit(tree);expect(expression).not.toBe("");const select=Function("renderer","frameworkOsEngineDeliveriesV1","productsRoot","buildMode","command","cutData","sourceEngineFacet","omittedEngines",ts.transpileModule("const result = "+expression+";",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return result;");for(const row of facetCases){const result=select("react",frameworkOsEngineDeliveriesV1,"/products","prototype",row.command,row.facet===null?undefined:{engineFacet:row.facet},row.source,[]) as readonly {id:string}[];expect(result.some(item=>item.id==="puzzle"),row.command+":"+row.facet).toBe(row.puzzle);}});

test("an isolated site builds from the session publication it holds", () => {
  const url = new URL("../📦️release.ts", import.meta.url);
  const tree = ts.createSourceFile(url.pathname, readFileSync(url, "utf8"), ts.ScriptTarget.Latest, true);
  let expression = "";
  const visit = (node: ts.Node): void => {
    if (ts.isVariableDeclaration(node) && node.name.getText(tree) === "sessionAlias") expression = node.initializer?.getText(tree) ?? "";
    ts.forEachChild(node, visit);
  };
  visit(tree);
  expect(expression).not.toBe("");
  const select = Function("ordinarySessionAlias", "localSiteSessionRoot", "playgroundSessionOutputPath", "playgroundSessionViteAlias", "sessionRoot", "plugin", `return (${expression})`);
  const root = join("fixture", "products");
  const sessionRoot = join(root, "browser", "release", "sessions");
  const ordinarySessionAlias = playgroundSessionViteAlias(sessionRoot, "block2d");
  for (const { catalog, path } of siteSessions) {
    const localSiteSessionRoot = catalog === null ? undefined : join(root, ...catalog);
    expect(select(ordinarySessionAlias, localSiteSessionRoot, playgroundSessionOutputPath, playgroundSessionViteAlias, sessionRoot, "block2d")).toEqual({
      find: ordinarySessionAlias.find,
      replacement: join(root, ...path),
    });
  }
});
