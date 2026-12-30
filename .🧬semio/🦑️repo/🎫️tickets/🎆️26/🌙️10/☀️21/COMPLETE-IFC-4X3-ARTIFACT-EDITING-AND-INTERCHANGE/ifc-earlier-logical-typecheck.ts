import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve,dirname} from 'node:path';
import {updates,pins,panel} from './ifc-earlier-logical-overlay.ts';
const sources=updates(),ts:typeof import('typescript')=createRequire(import.meta.url)('typescript'),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>{const src=sources.get(resolve(name));return src===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,src,language,true);};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...sources.keys(),resolve(dirname(panel),'app.ts')],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=> '\n'}));
for(const [path,source] of sources)console.log(JSON.stringify({path,pre:pins.get(path),post:createHash('sha256').update(source).digest('hex')}));
