import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {updates,files,preimages} from './ifc-selected-directrix-overlay.ts';
const sources=updates();sources.delete(files.index);const ts:typeof import('typescript')=createRequire(import.meta.url)('typescript'),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host),exists=host.fileExists.bind(host),readFile=host.readFile.bind(host);
host.fileExists=name=>sources.has(resolve(name))||exists(name);host.readFile=name=>sources.get(resolve(name))??readFile(name);host.getSourceFile=(name,language,onError,createNew)=>{const s=sources.get(resolve(name));return s===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,s,language,true)};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...sources.keys()],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=> '\n'}));
for(const[path,s]of updates())console.log(JSON.stringify({path,pre:preimages.get(path)??null,post:createHash('sha256').update(s).digest('hex')}));
