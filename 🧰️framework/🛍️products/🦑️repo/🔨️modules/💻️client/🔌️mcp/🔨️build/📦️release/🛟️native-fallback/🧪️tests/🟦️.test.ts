import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {nativeFallbackArgumentsV1,nativeFallbackDecisionV1,nativeFallbackDirectoryV1,nativeFallbackEnvironmentV1,nativeFallbackNoticeV1,nativeFallbackReasonV1} from "../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("the decision follows the vectors and the SQL oracle",()=>{
 const database=new Database(":memory:");
 try{
  for(const row of rows.decisions){
   const decided=nativeFallbackDecisionV1(row.platform,new Error(row.message),row.environment,rows.refusals);
   const oracle=database.query("select case when ?1='darwin' and exists(select 1 from json_each(?3) where instr(?2,value)>0) and ?4<>'off' then 1 else 0 end as fallback").get(row.platform,row.message,JSON.stringify(rows.refusals),(row.environment as Record<string,string>).SEMIO_REPO_NATIVE_FALLBACK??"") as {fallback:number};
   expect(decided,row.name).toBe(row.fallback);
   expect(Boolean(oracle.fallback),row.name).toBe(row.fallback);
  }
 }finally{database.close();}
});

test("the refusal text of the directory protocol and the declared custody-absent refusals are the triggers",()=>{
 expect(nativeFallbackDecisionV1("darwin",Error("Case-sensitive host filesystem required for a directory partition"),{})).toBe(true);
 expect(nativeFallbackDecisionV1("darwin",Error("another"),{})).toBe(false);
 for(const refusal of schema.definitions.Protocol.const.custodyAbsent)expect(nativeFallbackDecisionV1("darwin",Error(`Internal error: ${refusal}`),{})).toBe(true);
});

test("arguments, directory and environment are declared",()=>{
 for(const row of rows.arguments)expect(nativeFallbackArgumentsV1(row.manifest)).toEqual(row.argv);
 for(const row of rows.directory)expect(nativeFallbackDirectoryV1(row.home,row.digest)).toBe(row.path);
 const environment=nativeFallbackEnvironmentV1({RUSTC_WRAPPER:"repo",KEEP:"1"},"/c/d");
 expect(environment).toMatchObject({KEEP:"1",RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",RUSTC:"rustc",CARGO_BUILD_RUSTC:"rustc",CARGO_TARGET_DIR:"/c/d/t",CARGO_BUILD_BUILD_DIR:"/c/d/b"});
 expect(nativeFallbackNoticeV1()).toContain(schema.definitions.Protocol.const.notice.de);
 expect(nativeFallbackNoticeV1()).toContain(schema.definitions.Protocol.const.notice.en);
});

test("the release build continues through the same staging, signing and publication",()=>{
 const release=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 expect(release).toContain("nativeFallbackDecisionV1(process.platform,error,process.env)");
 const native=release.slice(release.indexOf("const compileNative"),release.indexOf("await shareBuiltArtifactsV1"));
 expect(native).toContain("stageFrozenRepoReleaseV1(");
 expect(native).toContain("requireExecutableCaptureV1(paths)");
 expect(release).toContain("native?compileNative:compile");
});

test("the failure reason names the first compiler error on its first line and carries the bounded tail",()=>{
 const output=["   Compiling a v0.1.0","error[E0599]: no method named `iter` found for struct `Listing`","  --> src/lib.rs:115:17","error: could not compile `a` (lib) due to 1 previous error","warning: build failed, waiting for other jobs to finish..."].join("\n"),failure=Object.assign(Error("repo:install failed (101)"),{tail:"x".repeat(5000)+output});
 const reason=nativeFallbackReasonV1(failure);
 expect(reason.split("\n")[0]).toBe("repo:install failed (101): error[E0599]: no method named `iter` found for struct `Listing`");
 expect(reason.endsWith("waiting for other jobs to finish...")).toBe(true);
 expect(reason.length).toBeLessThanOrEqual(400+2+schema.definitions.Protocol.const.causeCharacters+1+schema.definitions.Protocol.const.tailCharacters);
 const plain=Object.assign(Error("repo:install failed (101)"),{tail:"linker failed\nerror: could not compile `a`"});
 expect(nativeFallbackReasonV1(plain).split("\n")[0]).toBe("repo:install failed (101)");
 expect(nativeFallbackReasonV1(Object.assign(Error("x"),{tail:"error: linking with `cc` failed"})).split("\n")[0]).toBe("x: error: linking with `cc` failed");
 expect(nativeFallbackReasonV1(Error("plain"))).toBe("plain");
});

test("the first compiler error line agrees with an independent regular expression engine",()=>{
 const output=["warning: unused","error: could not compile `a`","error[E0432]: unresolved import `x`","error: linking failed"].join("\n"),policy=schema.definitions.Protocol.const;
 const python=Bun.spawnSync(["python3","-c","import re,sys\npattern=re.compile(sys.argv[1])\nprint(next((row.strip() for row in sys.stdin.read().split('\\n') if pattern.search(row.strip())),''))",policy.causePattern],{stdin:new TextEncoder().encode(output)});
 expect(nativeFallbackReasonV1(Object.assign(Error("f"),{tail:output})).split("\n")[0]).toBe(`f: ${python.stdout.toString().trim()}`);
});
