/** 🧷️ Every part a person can reach only because the shell mounts it: a shell that lost a mount keeps its module and its own laws green, so the mount is named here. @see ../🧫️fixtures/🧷️mounts/🔣️.json */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { describe, expect, test } from "vitest";
import corpus from "../🧫️fixtures/🧷️mounts/🔣️.json";

const source = ts.createSourceFile("shell.tsx", readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../🟦️.tsx"), "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);

const mounted = (kind: string): ReadonlySet<string> => {
  const names = new Set<string>();
  const visit = (node: ts.Node): void => {
    if (kind === "element" && (ts.isJsxOpeningElement(node) || ts.isJsxSelfClosingElement(node))) names.add(node.tagName.getText(source));
    if (kind === "hook" && ts.isCallExpression(node)) names.add(node.expression.getText(source));
    ts.forEachChild(node, visit);
  };
  visit(source);
  return names;
};

describe("the shell's mounts", () => {
  for (const mount of corpus.mounts) test(`${mount.name} offers ${mount.offers}`, () => expect(mounted(mount.kind)).toContain(mount.name));
});
