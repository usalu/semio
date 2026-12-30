/** 💬️ The TypeScript compiler's own parse of the shared comment cases: a comment is inside a definition when a bracket of a node other than a module block encloses it. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";

const root = join(import.meta.dir, "../..");
const cases: { name: string; path: string; content: string; findings: { statute: string; line: number }[] }[] = JSON.parse(readFileSync(join(root, "🧪️tests/🧫️fixtures/📏️rule-findings/🔣️vectors.json"), "utf8")).comment;
const rule = JSON.parse(readFileSync(join(root, "🧬️schema/🔣️statutes.json"), "utf8")).rules.find((entry: { kind: string }) => entry.kind === "comment");

/** 🔎️ The findings of one TypeScript source as `statute:line`. */
function findings(path: string, content: string): string[] {
  const source = ts.createSourceFile(path, content, ts.ScriptTarget.Latest, true);
  const comments = new Map<number, ts.CommentRange>();
  const enclosed: [number, number][] = [];
  const visit = (node: ts.Node): void => {
    for (const range of [...(ts.getLeadingCommentRanges(content, node.pos) ?? []), ...(ts.getTrailingCommentRanges(content, node.end) ?? [])]) comments.set(range.pos, range);
    const children = node.getChildren(source);
    const open = children.find((child) => child.kind === ts.SyntaxKind.OpenBraceToken || child.kind === ts.SyntaxKind.OpenParenToken || child.kind === ts.SyntaxKind.OpenBracketToken);
    const close = children.findLast((child) => child.kind === ts.SyntaxKind.CloseBraceToken || child.kind === ts.SyntaxKind.CloseParenToken || child.kind === ts.SyntaxKind.CloseBracketToken);
    if (open && close && !ts.isModuleBlock(node)) enclosed.push([open.getStart(source), close.getStart(source)]);
    children.forEach(visit);
  };
  visit(source);
  return [...comments.values()]
    .sort((left, right) => left.pos - right.pos)
    .filter((range) => {
      const text = content.slice(range.pos, range.end);
      const body = text.replace(/^(\/\/|\/\*)[*! \t]*/, "");
      const allowed = (text.startsWith("/**") && text.length > 4) || ["TODO", "#region", "#endregion", ...rule.exempt].some((prefix: string) => body.startsWith(prefix));
      return !allowed && enclosed.some(([start, end]) => range.pos > start && range.pos < end);
    })
    .map((range) => `${range.kind === ts.SyntaxKind.MultiLineCommentTrivia ? rule.block : rule.inline}:${source.getLineAndCharacterOfPosition(range.pos).line + 1}`);
}

for (const scenario of cases.filter((entry) => entry.path.endsWith(".ts"))) {
  test(`comment rule, ${scenario.name}`, () => {
    expect(findings(scenario.path, scenario.content)).toEqual(scenario.findings.map((finding) => `${finding.statute}:${finding.line}`));
  });
}
