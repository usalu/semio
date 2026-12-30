import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {updates,panelPreimage} from './ifc-quantity-display-overlay.ts';
const sources=updates(),ts:typeof import('typescript')=createRequire(import.meta.url)('typescript'),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
host.getSourceFile=(name,language,onError,createNew)=>{const s=sources.get(resolve(name));return s===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,s,language,true)};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...sources.keys()],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=> '\n'}));
for(const[path,s]of sources)console.log(JSON.stringify({path,pre:panelPreimage,post:createHash('sha256').update(s).digest('hex')}));
