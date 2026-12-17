/** 🧪️ Strictly checks staged patch files through an in-memory TypeScript compiler host. */
import { applyPatch, parsePatch } from "diff";
import ts from "typescript";
import { dirname, resolve } from "node:path";
const staged = await Bun.file(new URL(process.argv[2] ?? "selected-file-wiring-candidate.patch",import.meta.url)).text();
const virtual = new Map<string,string>();
for (const patch of parsePatch(staged)) {
 const name = resolve(patch.newFileName!.replace(/^b\//,""));
 const old = patch.oldFileName === "/dev/null" ? "" : await Bun.file(resolve(patch.oldFileName!.replace(/^a\//,""))).text();
 const result = applyPatch(old, patch);
 if (result === false) throw Error(`patch no longer applies: ${name}`);
 virtual.set(name,result);
}
const config = ts.readConfigFile("tsconfig.json",ts.sys.readFile);
if (config.error) throw Error(ts.flattenDiagnosticMessageText(config.error.messageText,"\n"));
const parsed = ts.parseJsonConfigFileContent(config.config,ts.sys,process.cwd());
const host = ts.createCompilerHost(parsed.options);
const read = host.readFile.bind(host), exists = host.fileExists.bind(host), directoryExists = host.directoryExists!.bind(host), get = host.getSourceFile.bind(host);
const directories = new Set([...virtual.keys()].map(name=>dirname(name)));
host.readFile = name => virtual.get(resolve(name)) ?? read(name);
host.fileExists = name => virtual.has(resolve(name)) || exists(name);
host.directoryExists = name => directories.has(resolve(name)) || directoryExists(name);
host.getSourceFile = (name,languageVersion,onError,shouldCreateNewSourceFile) => {
 const text = virtual.get(resolve(name));
 return text === undefined ? get(name,languageVersion,onError,shouldCreateNewSourceFile) : ts.createSourceFile(name,text,languageVersion,true);
};
const program = ts.createProgram([...virtual.keys()].filter(name=>name.endsWith(".ts")),parsed.options,host);
const errors = ts.getPreEmitDiagnostics(program);
if (errors.length) {
 console.error(ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:()=>process.cwd(),getCanonicalFileName:name=>name,getNewLine:()=>"\n"}));
 process.exitCode = 1;
} else console.log(`strict TypeScript passed for ${virtual.size} staged files`);
