import {test,expect} from "bun:test";
import {basename,delimiter,dirname,join} from "node:path";
import {spawnSync} from "node:child_process";
import {publishedCargoExecutionEnvironmentV1} from "../🟦️.ts";
import fixture from "./handoff.json" with {type:"json"};

test("only the repo owner binds its held executable for nested commands",()=>{
 const root=process.cwd(),artifact=join(root,"published",process.platform==="win32"?"repo.exe":"repo"),dir=dirname(artifact),other=join(root,"other"),env={SEMIO_REPO_BINARY:fixture.stale,PATH:[other,dir,other].join(delimiter),OTHER:"kept"};
 const actual=publishedCargoExecutionEnvironmentV1(join(root,fixture.owner),process.platform==="win32"?"repo.exe":"repo",root,artifact,env);
 expect(actual).toEqual({...env,SEMIO_REPO_BINARY:artifact,PATH:[dir,other,other].join(delimiter)});
 expect(publishedCargoExecutionEnvironmentV1(join(root,fixture.otherOwner),"repo",root,artifact,env)).toEqual(env);
 expect(publishedCargoExecutionEnvironmentV1(join(root,fixture.owner),"another",root,artifact,env)).toEqual(env);
});

test("relative PATH aliases use the child workspace",()=>{
 const root=join(process.cwd(),"workspace"),artifact=join(root,"published",process.platform==="win32"?"repo.exe":"repo"),actual=publishedCargoExecutionEnvironmentV1(join(root,fixture.owner),process.platform==="win32"?"repo.exe":"repo",root,artifact,{PATH:["published",join(root,"published"),"tools"].join(delimiter)});
 expect(actual.PATH).toBe([dirname(artifact),"tools"].join(delimiter));
});

test("a child observes the bound executable and resolves a command through PATH",()=>{
 const root=process.cwd(),artifact=process.execPath,env=publishedCargoExecutionEnvironmentV1(join(root,fixture.owner),process.platform==="win32"?"repo.exe":"repo",root,artifact,{...process.env,SEMIO_REPO_BINARY:fixture.stale});
 const source='const {spawnSync}=require("node:child_process");const {basename}=require("node:path");const c=spawnSync(basename(process.env.SEMIO_REPO_BINARY),["-e","process.stdout.write(\\"resolved\\")"],{encoding:"utf8",env:process.env});process.stdout.write(JSON.stringify({binary:process.env.SEMIO_REPO_BINARY,path:process.env.PATH,status:c.status,output:c.stdout}));';
 const child=spawnSync(process.execPath,["-e",source],{cwd:root,env,encoding:"utf8"});
 expect(child.status).toBe(0);
 expect(JSON.parse(child.stdout)).toEqual({binary:artifact,path:env.PATH,status:0,output:"resolved"});
});

test.skipIf(process.platform!=="win32")("Windows merges PATH case variants and removes equivalent candidate aliases",()=>{
 const root=process.cwd(),artifact=join(root,"published","repo.exe"),directory=dirname(artifact),env={Path:[directory.toUpperCase(),"tools"].join(delimiter),PATH:[join(directory,"."),"other"].join(delimiter),semio_repo_binary:fixture.stale};
 expect(publishedCargoExecutionEnvironmentV1(join(root,fixture.owner),"repo.exe",root,artifact,env)).toEqual({PATH:[directory,"tools","other"].join(delimiter),SEMIO_REPO_BINARY:artifact});
});
