import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {path,pre,triangleSource} from './ifc-curvilinear-triangle-overlay.ts';
const input=readFileSync(path,'utf8');assert.equal(createHash('sha256').update(input).digest('hex'),pre);const source=triangleSource(input);
const ts:typeof import('typescript')=createRequire(import.meta.url)('typescript'),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>resolve(name)===path?ts.createSourceFile(name,source,language,true):read(name,language,onError,createNew);
const errors=ts.getPreEmitDiagnostics(ts.createProgram([path],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=> '\n'}));console.log(JSON.stringify({path,pre,post:createHash('sha256').update(source).digest('hex')}));
