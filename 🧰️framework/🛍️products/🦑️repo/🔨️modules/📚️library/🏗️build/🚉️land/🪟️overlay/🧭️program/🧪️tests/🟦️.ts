import {expect,test} from "bun:test";
import {cpSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,sep} from "node:path";
import ts from "typescript";
import {readLandPolicyV1,type LandChangesetV1} from "../../../🟦️.ts";
import {landBuildOverlayV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};

const verdict=(root:string)=>{
 const options=ts.convertCompilerOptionsFromJson(fixture.tsconfig,root).options,program=ts.createProgram(fixture.named.map(name=>join(root,name)),options);
 const name=(file:string)=>relative(root,file).split(sep).join("/");
 return {
  diagnostics:ts.getPreEmitDiagnostics(program).map(found=>({file:found.file?name(found.file.fileName):"",code:found.code})),
  program:program.getSourceFiles().filter(source=>!program.isSourceFileDefaultLibrary(source)).map(source=>name(source.fileName)).sort(),
 };
};

test("a type check in an overlay loads each source once and judges every importer against the staged files, like the full program of the applied tree",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-program-")));
 try{
  const live=join(directory,"live"),overlay=join(directory,"land","overlay"),full=join(directory,"full");
  for(const [path,text] of Object.entries(fixture.files))put(join(live,path),text);
  cpSync(live,full,{recursive:true});
  put(join(full,fixture.staged.path),fixture.staged.text);
  const changeset={stage:{},entries:[{path:fixture.staged.path,op:"write"}],bytes:new Map([[fixture.staged.path,new TextEncoder().encode(fixture.staged.text)]])} as unknown as LandChangesetV1;
  await landBuildOverlayV1(live,overlay,changeset,{},readLandPolicyV1());
  const reference=verdict(full),found=verdict(overlay);
  expect(reference.diagnostics).toEqual(fixture.expected.diagnostics);
  expect(found.diagnostics).toEqual(reference.diagnostics);
  expect(found.program).toEqual(reference.program);
  expect(found.program).toEqual([...fixture.expected.program].sort());
 }finally{rmSync(directory,{recursive:true,force:true});}
});
