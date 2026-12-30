import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./🧫️remodel-release-routes.json";

const distribution = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts";
const inference = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs";

const commands = (path: string, match: (node: ts.Node) => string | undefined) => {
  const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  const found = new Set<string>();
  const visit = (node: ts.Node) => {
    const name = match(node);
    if (name) found.add(name);
    ts.forEachChild(node, visit);
  };
  visit(source);
  return found;
};

test("the inferred Remodel release commands are registered at the distribution entry", () => {
  const graph = commands(inference, node => {
    if (!ts.isTemplateExpression(node) || node.templateSpans.length !== 1) return;
    const [span] = node.templateSpans;
    const command = /^repo .*distribution\/📜️script\.ts ([^ ]+) $/u.exec(node.head.text)?.[1];
    if (!command || !ts.isIdentifier(span.expression) || span.expression.text !== "variant") return;
    const [route] = cases.filter(row => row.command === command);
    if (route && span.literal.text === ` ${route.renderer} ${route.profile}`) return `${command} ${route.variant}${span.literal.text}`;
  });
  const router = commands(distribution, node => {
    if (!ts.isCallExpression(node) || !ts.isPropertyAccessExpression(node.expression) || node.expression.name.text !== "register") return;
    const name = node.arguments[0];
    return name && ts.isStringLiteral(name) ? name.text : undefined;
  });
  for (const route of cases) {
    expect(graph.has(`${route.command} ${route.variant} ${route.renderer} ${route.profile}`)).toBe(true);
    expect(router.has(route.command)).toBe(true);
  }
});
