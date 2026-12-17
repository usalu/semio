import ts from "typescript";
import {resolve} from "node:path";
import config from "./wand-pending-candidate.vitest";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/";
const source=resolve(root+"🟦️.tsx"),test=resolve(root+"🧪️tests/🖱️selection-focus/🟦️.tsx"),fixture=resolve(root+"🧪️tests/🧫️fixtures/🖱️selection-focus/🔣️.json");
const plugin=(config as any).plugins[0],original=await Bun.file(test).text();
process.env.WAND_CANDIDATE="1";
const overlays=new Map<string,string>();
for(const file of [source,test,fixture]){const value=plugin.transform(await Bun.file(file).text(),file);if(typeof value!=="string")throw new Error(`Missing candidate: ${file}`);overlays.set(file,value);}
const parsed=ts.readConfigFile("tsconfig.json",ts.sys.readFile),options=ts.convertCompilerOptionsFromJson(parsed.config.compilerOptions,process.cwd()).options;
const host=ts.createCompilerHost(options),read=host.readFile.bind(host);
host.readFile=file=>overlays.get(resolve(file))??read(file);
host.getSourceFile=(file,languageVersion)=>{const contents=host.readFile(file);return contents===undefined?undefined:ts.createSourceFile(file,contents,languageVersion);};
const program=ts.createProgram([test],options,host);
const diagnostics=ts.getPreEmitDiagnostics(program).filter(d=>d.file&&(resolve(d.file.fileName)===source||resolve(d.file.fileName)===test&&(d.start??0)>=original.length));
if(diagnostics.length){console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCanonicalFileName:f=>f,getCurrentDirectory:()=>process.cwd(),getNewLine:()=>"\n"}));process.exit(1);}
console.log("No candidate overlay or appended mounted-test diagnostics");
