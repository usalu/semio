import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {sealedProofsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const images=(kernel:string[][])=>kernel.map(([path,sha256])=>({path:path!,sha256:sha256!}));

test("a publication parses each file content once, however many kernels hold it, as the python oracle counts it (fixture, language-agnostic)",()=>{
 const proofs=sealedProofsV1();
 const parsed=fixture.kernels.map(kernel=>{const open=proofs.unproven(images(kernel));proofs.prove(open);return open.map(file=>file.path);});
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(parsed).toEqual(fixture.parsed);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.parsed);
});

test("a file that was checked but not proven is parsed again",()=>{
 const proofs=sealedProofsV1(),first=images(fixture.kernels[0]!);
 proofs.unproven(first);
 expect(proofs.unproven(first)).toEqual(first);
});

test("proofs cannot cross compiler identities",()=>{
 const proofs=sealedProofsV1(),files=images(fixture.kernels[0]!);
 proofs.prove(files,"compiler-a");expect(proofs.unproven(files,"compiler-a")).toEqual([]);expect(proofs.unproven(files,"compiler-b")).toEqual(files);
});
