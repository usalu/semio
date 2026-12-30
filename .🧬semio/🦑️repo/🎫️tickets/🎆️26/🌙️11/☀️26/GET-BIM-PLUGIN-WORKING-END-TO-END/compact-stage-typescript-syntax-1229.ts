import { resolve } from "node:path";
import ts from "typescript";
import { landChangesetV1, landClosureIdentityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const folder = process.argv[2];
if (!folder || !/^[a-z0-9][a-z0-9-]{0,15}$/u.test(folder) || process.argv[3]) throw Error("Pass the reviewed compact stage folder name");
const dirs = ["01", "02", "03", "04", "05", "06"];
const parts = dirs.map(part => landChangesetV1(resolve(import.meta.dirname, "🗑️generated", folder, part)));
const problems: {path:string; line:number; message:string}[] = [];
const decode = new TextDecoder("utf-8",{fatal:true});
let scripts = 0;

for (const part of parts) {
 for (const [path, content] of part.bytes) {
  if (!/\.[cm]?[jt]sx?$/u.test(path)) continue;
  scripts++;
  const source = ts.createSourceFile(path, decode.decode(content), ts.ScriptTarget.Latest, true);
  const report = (at: number, message: string) => {
   problems.push({path, line: source.getLineAndCharacterOfPosition(at).line+1, message});
  };
  for (const error of source.parseDiagnostics) report(error.start ?? 0,ts.flattenDiagnosticMessageText(error.messageText," "));
  visit(source);

  function visit(node: ts.Node): void {
   if (ts.isInterfaceDeclaration(node) || ts.isTypeLiteralNode(node)) {
    const properties = new Set<string>();
    for (const member of node.members) {
     if (!ts.isPropertySignature(member) || !ts.isIdentifier(member.name) && !ts.isStringLiteral(member.name) && !ts.isNumericLiteral(member.name)) continue;
     if (properties.has(member.name.text)) report(member.getStart(source), "Duplicate property " + member.name.text);
     properties.add(member.name.text);
    }
   }
   ts.forEachChild(node, visit);
  }
 }
}
console.log(JSON.stringify({closure:landClosureIdentityV1(parts), scripts, totalProblems:problems.length, problems:problems.slice(0,20)},null,2));
process.exitCode = Number(problems.length > 0);
