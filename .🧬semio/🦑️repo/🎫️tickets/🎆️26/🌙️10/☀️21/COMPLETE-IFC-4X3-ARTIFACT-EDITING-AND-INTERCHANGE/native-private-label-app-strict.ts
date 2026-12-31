/** 🔍 Bounded strict virtual-program check; aborts before diagnostics when the source cap is hit. */
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import {labelAppOverlayV1} from "./native-private-label-app-overlay";
import {labelPanelOverlayV1} from "./native-private-label-panel-overlay";
import {labelSessionOverlayV1} from "./native-private-label-session-overlay";
import {labelWorkerOverlayV1} from "./native-private-label-worker";
import {labelRetentionOverlayV1} from "./native-private-label-retention";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards"),session=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts"),worker=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts"),owner=resolve(root,"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts");
const app=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const panel=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts");
const updates=new Map([[app,labelAppOverlayV1(readFileSync(app,"utf8"))],[panel,labelPanelOverlayV1(readFileSync(panel,"utf8"))],[session,labelSessionOverlayV1(readFileSync(session,"utf8"))],[worker,labelWorkerOverlayV1(readFileSync(worker,"utf8"))],[owner,labelRetentionOverlayV1(readFileSync(owner,"utf8"))]]);
const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true,types:[]};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host),exists=host.fileExists.bind(host),readFile=host.readFile.bind(host);let loaded=0;
host.fileExists=name=>updates.has(resolve(name))||exists(name);host.readFile=name=>updates.get(resolve(name))??readFile(name);
host.getSourceFile=(name,lang,onerr,fresh)=>{if(++loaded>500)throw Error("Held label strict check stopped at 500 source files");const value=updates.get(resolve(name));return value===undefined?read(name,lang,onerr,fresh):ts.createSourceFile(name,value,lang,true)};
const program=ts.createProgram([app,panel,session,worker,owner],options,host),errors=ts.getPreEmitDiagnostics(program);
if(errors.length){console.error(ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:name=>name,getNewLine:()=>"\n"}));process.exitCode=1}else console.log(JSON.stringify({strict:true,loaded,diagnostics:0}));
