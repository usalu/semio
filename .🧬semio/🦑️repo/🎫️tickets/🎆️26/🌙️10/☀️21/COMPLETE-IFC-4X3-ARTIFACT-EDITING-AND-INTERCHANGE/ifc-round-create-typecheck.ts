import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {author,schema,app,index,pins,authorSource,schemaSource,appSource,indexSource} from './ifc-round-create-overlay.ts';
const transforms=new Map([[author,authorSource],[schema,schemaSource],[app,appSource],[index,indexSource]]),sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');assert.equal(createHash('sha256').update(s).digest('hex'),hash);return[path,transforms.get(path)!(s)] as const;}));
const ts:typeof import('typescript')=createRequire(import.meta.url)('typescript'),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>{const s=sources.get(resolve(name));return s===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,s,language,true);};
const errors=ts.getPreEmitDiagnostics(ts.createProgram([...sources.keys()].filter(x=>x!==index&&x!==schema),options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:n=>n,getNewLine:()=> '\n'}));for(const[path,s]of sources)console.log(JSON.stringify({path,pre:pins.get(path),post:createHash('sha256').update(s).digest('hex')}));
