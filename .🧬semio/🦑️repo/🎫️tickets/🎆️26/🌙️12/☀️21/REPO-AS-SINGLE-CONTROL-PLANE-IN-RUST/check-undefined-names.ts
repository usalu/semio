import ts from "typescript";
import { readFileSync } from "node:fs";
const [list, part, parts] = [process.argv[2]!, Number(process.argv[3]), Number(process.argv[4])];
const files = readFileSync(list, "utf8").split("\n").filter(Boolean).filter((_, i) => i % parts === part);
const codes = new Set([2304, 2552, 18004, 2448]);
const program = ts.createProgram(files, { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext, lib: ["lib.esnext.d.ts", "lib.dom.d.ts", "lib.dom.asynciterable.d.ts"], types: [], noResolve: true, noEmit: true, skipLibCheck: true, allowImportingTsExtensions: true, jsx: ts.JsxEmit.Preserve, strict: false });
const names = new Set(["Bun", "process", "Buffer", "NodeJS", "require", "__dirname", "__filename", "global", "setImmediate", "clearImmediate", "BufferEncoding", "module", "HTMLRewriter"]);
let checked = 0;
for (const file of files) {
  const source = program.getSourceFile(file);
  if (!source) { console.log(`MISSING ${file}`); continue; }
  checked++;
  for (const d of [...program.getSyntacticDiagnostics(source), ...program.getSemanticDiagnostics(source).filter((x) => codes.has(x.code))]) {
    const text = ts.flattenDiagnosticMessageText(d.messageText, " ");
    if (names.has(/'([^']+)'/.exec(text)?.[1] ?? "")) continue;
    console.log(`${file}:${source.getLineAndCharacterOfPosition(d.start ?? 0).line + 1} TS${d.code} ${text}`);
  }
}
console.log(`part ${part}: ${checked} of ${files.length} files checked, peak ${Math.round(process.memoryUsage.rss() / 1048576)} MB`);
