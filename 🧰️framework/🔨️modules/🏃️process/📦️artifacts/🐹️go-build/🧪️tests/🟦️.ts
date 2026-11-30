import {createIssuedResourceControlV1} from "../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type {ScriptInvocation} from "../../../🧭️routing/📥️invocation/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../🧪️testing/📥️invocation/🟦️.ts";
import { expect,test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync,mkdtempSync,readFileSync,writeFileSync } from "node:fs";
import { dirname,isAbsolute,join } from "node:path";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import { buildGoArtifactsV1,goBuildArgumentsV1 } from "../🟦️.ts";
test("Go optimizer policy and schema are explicit and match the independent validator",()=>{
 const validate=new Ajv({strict:true}).compile(schema),base={version:1,cwd:"/owner",captureDirectory:"/captures",leaseDirectory:"/leases",budgetMs:0};
 for(const row of fixture.modes){expect(validate({...base,mode:row.mode})).toBe(true);expect(goBuildArgumentsV1(row.mode as "prototype"|"release",["."])).toEqual([...fixture.common,...row.flags,"."]);}
 for(const mode of ["dev","ship",undefined])expect(validate({...base,...(mode?{mode}:{})})).toBe(false);
 expect(()=>goBuildArgumentsV1("prototype",["-ldflags=-s -w","."])).toThrow();expect(()=>goBuildArgumentsV1("prototype",["-buildvcs=true","."])).toThrow();
});
test("Go compiles both modes, publishes immutable outputs and matches the standard compiler runtime",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"g-"));writeFileSync(join(directory,"go.mod"),'module mode-fixture\n\ngo 1.25\n');writeFileSync(join(directory,"main.go"),fixture.source);
 const environment={...process.env,GOWORK:"off",GOPROXY:"off",GOTOOLCHAIN:"local",GOCACHE:join(directory,"cache")};
 for(const row of fixture.modes){const binary=join(directory,"dist/build",row.mode,`fixture${process.platform==="win32"?".exe":""}`),policy={version:1 as const,mode:row.mode as "prototype"|"release",cwd:directory,captureDirectory:join(directory,"c"),leaseDirectory:process.env.SEMIO_TEST_ARTIFACT_DIR!,budgetMs:120000};await buildGoArtifactsV1(["-o",binary,"."],policy,{environment,control:fixtureAdmissionV1(original)});const actual=spawnSync(binary,[],{encoding:"utf8"});expect(actual.status).toBe(0);expect(actual.stdout).toBe(fixture.stdout);
 const metadata=spawnSync("go",["version","-m",binary],{encoding:"utf8"});expect(metadata.status).toBe(0);expect(metadata.stdout).toContain(row.mode==="prototype"?"-gcflags":"-trimpath");
 const oracle=spawnSync("go",["run",...fixture.common,...row.flags,"."],{cwd:directory,env:environment,encoding:"utf8",timeout:120000});expect(oracle.status).toBe(0);expect(oracle.stdout).toBe(actual.stdout);}
}),300000);

/** 🧭️ The directory above `start` that holds `go.work`. */
function goWorkRootV1(start:string):string{let directory=start;while(!existsSync(join(directory,"go.work"))){const parent=dirname(directory);if(parent===directory)throw Error("go.work not found above "+start);directory=parent;}return directory;}

test("go.work lists only existing modules inside the checkout by relative path, as the Go toolchain reads it",()=>{
 const root=goWorkRootV1(import.meta.dir),file=join(root,"go.work"),text=readFileSync(file,"utf8");
 const listed=[...text.matchAll(/^use \(\n([^)]*)\n\)/gmu)].flatMap(block=>block[1]!.split("\n").map(line=>line.trim()).filter(line=>line!==""));
 const oracle=spawnSync("go",["work","edit","-json",file],{cwd:root,env:{...process.env,GOWORK:"off",GOPROXY:"off",GOTOOLCHAIN:"local"},encoding:"utf8",timeout:60000});
 expect(oracle.status,oracle.stderr).toBe(0);
 const reported=(JSON.parse(oracle.stdout).Use as {DiskPath:string}[]).map(row=>row.DiskPath);
 expect(listed).toEqual(reported);
 for(const module of listed){expect(isAbsolute(module),module).toBe(false);expect(module.split("/").includes(".."),module).toBe(false);expect(module.includes(".cache/"),module).toBe(false);expect(existsSync(join(root,module,"go.mod")),module).toBe(true);}
});

/** 🎛️ Owns this fixture compiler phase with its actual signal and fixed test deadline. */
function fixtureAdmissionV1(original:ScriptInvocation,signal?:AbortSignal){return createIssuedResourceControlV1(original,"fixture:go-build",120000,signal);}
