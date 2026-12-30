import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {file,candidate as proposed} from './ifc-terrain-separation-overlay.ts';
const preimage='';const update=()=>proposed;
const candidate=update(),ts:typeof import('typescript')=createRequire(import.meta.url)('typescript'),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
host.getSourceFile=(name,language,onError,createNew)=>resolve(name)===file?ts.createSourceFile(name,candidate,language,true):read(name,language,onError,createNew);
const errors=ts.getPreEmitDiagnostics(ts.createProgram([file],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=> '\n'}));console.log(JSON.stringify({file,preimage,postimage:createHash('sha256').update(candidate).digest('hex')}));
