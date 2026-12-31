import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir,mkdtemp,rm,writeFile } from "node:fs/promises";
import { dirname,join } from "node:path";
import { bimBrowserAcceptanceArgsV1,bimBrowserCompilerInputV1,bimComponentSourcePathV1 } from "./bim-candidate-browser-input.ts";
import vectors from "./bim-candidate-browser-input.vectors.json";

for(const row of vectors)test("browser compiler input "+row.name,async()=>{
  using database=new Database(":memory:");
  const oracle=database.query(`select (count(distinct c.value)=1 and min(c.value)='actual') as valid
    from json_each(?1) t join json_each(?2) c on c.key=t.key where t.value='wasi'`)
    .get(JSON.stringify(row.targets),JSON.stringify(row.claims)) as {valid:number};
  expect(Boolean(oracle.valid)).toBe(row.valid);
  const proofRoot=await mkdtemp(join(import.meta.dirname,"🗑️generated","wb-")),compiler=join(proofRoot,"compiler"),source=join(proofRoot,"source");
  const actual=Bun.SHA256.hash("model-source","hex"),changed=Bun.SHA256.hash("different-source","hex");
  try{
    for(const root of [compiler,source]){
      const path=join(root,bimComponentSourcePathV1);
      await mkdir(dirname(path),{recursive:true});
      await writeFile(path,"model-source");
    }
    const proof={schema:"semio.cargo.provenance-receipt/v1",cwd:compiler,status:0,
      strings:[join(compiler,bimComponentSourcePathV1),"file"],
      inputs:row.claims.map(claim=>[0,1,claim==="actual"?actual:changed]),
      units:row.targets.map((target,index)=>({message:{filenames:["/target/"+(target==="wasi"?"wasm32-wasip2":"host")+"/release/component.wasm"]},inputs:[index]}))};
    const result=bimBrowserCompilerInputV1(proof,compiler,source);
    if(row.valid)expect(await result).toEqual({path:bimComponentSourcePathV1,sha256:actual});
    else await expect(result).rejects.toThrow();
  }finally{await rm(proofRoot,{recursive:true,force:true});}
});

test("the artifact handoff produces arguments accepted by the full browser gate",()=>{
  const pin="a".repeat(64),other="b".repeat(64),root=join(import.meta.dirname,"🗑️generated");
  const input={candidate:join(root,"site"),candidatePin:pin,sourceRoot:join(root,"held"),sourceOrigin:root,sourceCut:other,
    build:{path:join(root,"build.json"),pin},provenance:join(root,"provenance.json"),component:other,
    compilerInput:{path:bimComponentSourcePathV1,sha256:pin}};
  const args=bimBrowserAcceptanceArgsV1(input);
  expect(args).toContain("--pages-full");
  expect(args.at(-1)).toBe(pin+"="+bimComponentSourcePathV1);
  expect(()=>bimBrowserAcceptanceArgsV1({...input,build:{...input.build,pin:"wrong"}})).toThrow();
});
