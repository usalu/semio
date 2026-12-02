import ts from "typescript";
import path from "node:path";
const roots = ["🔝️Navbar","🔳️ButtonGroup","📨️UIDialog","💬️Dialog","🗨️Popover","🪢️SharedBorderRow"].map(name=>path.resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements",name,"🟦️.tsx"));
roots.push(path.resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.ts"));
for (const name of ["🤖️AgentApprovals", "🏘️SpaceBrowser", "🔐️HubSignIn"]) {
  roots.push(path.resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements", name, "🟦️.tsx"));
}
const {config,error} = ts.readConfigFile("tsconfig.json",ts.sys.readFile);
if(error)throw new Error(ts.flattenDiagnosticMessageText(error.messageText,"\n"));
const {options} = ts.convertCompilerOptionsFromJson(config.compilerOptions,process.cwd());
const program = ts.createProgram(roots,options);
let failures = 0;
for(const file of roots){
  const source = program.getSourceFile(file);
  if(!source)throw new Error("Missing source "+file);
  for(const entry of [...program.getSyntacticDiagnostics(source),...program.getSemanticDiagnostics(source)]){
    console.error(ts.formatDiagnosticsWithColorAndContext([entry], {getCurrentDirectory:()=>process.cwd(), getNewLine:()=>"\n", getCanonicalFileName:name=>name}));
    failures++;
  }
}
console.log(roots.length+" shared sources, "+failures+" diagnostics");
process.exitCode = failures?1:0;
