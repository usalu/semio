# 🩹️ Proposed change to `ensure.test.ts` (for lean-builds, 28 December)

**State:** not part of any stage. `compiler-volume-reborn-when-idle-r2-stage` is on hold until lean-builds answers.

## Reason

The stage makes a command without `SEMIO_COMPILER_CHILD_REBIRTH` ask for a rebirth in the mode `automatic`. The test on live guarantees the opposite: an undersized child is left untouched unless the command explicitly asks. With the stage's program and live's test, two tests of the file are red:

- "lane birth is demanded, and an idle rebirth attempted, exactly when an authorized Darwin command finds no born, committed and present lane"
- "an undersized child is left untouched unless the command explicitly asks for its rebirth"

## What would change in the guarantee

- Without the variable a command now reaches the rebirth (in `automatic` mode, which only advises while `automaticOrigins` is empty); `off` and unknown values still do not.
- The test's ports gain the doubles for finishing a kept copy and for the once-a-day stamp.

## Exact diff (against live at the time of writing)

```diff
--- a/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/ensure.test.ts
+++ b/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/ensure.test.ts
@@ -14,7 +14,7 @@
  const decide=db.query("SELECT ?1='darwin' AND ?2 AND ?3 AND NOT (?4 AND ?5) AS birth, ?1='darwin' AND ?2 AND ?3 AND ?4 AND ?5 AS rebirth");
  for(const row of rows){
   let births=0,rebirths=0;
-  const ports={process:{platform:row.platform,env:{}},darwinRustBirthAuthorizedV1:()=>row.authorized,requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryQuotedDarwinCompilerPlacementV1:()=>row.quoted?{}:undefined,repositoryCommittedDarwinCompilerLaneV1:()=>row.committed,repositoryFundedDarwinCompilerPresentV1:()=>row.present,provisionDarwinCompilerSubstrateV1:async()=>{births++;},rebirthUndersizedDarwinCompilerChildV1:async(_i:unknown,_c:unknown,mode?:string)=>{expect(mode).toBeUndefined();rebirths++;return {verdict:"fit"};}};
+  const ports={finishDarwinCompilerChildCarryV1:async()=>{},process:{platform:row.platform,env:{}},darwinRustBirthAuthorizedV1:()=>row.authorized,requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryQuotedDarwinCompilerPlacementV1:()=>row.quoted?{}:undefined,repositoryCommittedDarwinCompilerLaneV1:()=>row.committed,repositoryFundedDarwinCompilerPresentV1:()=>row.present,provisionDarwinCompilerSubstrateV1:async()=>{births++;},rebirthUndersizedDarwinCompilerChildV1:async(_i:unknown,_c:unknown,mode?:string)=>{expect(mode).toBeUndefined();rebirths++;return {verdict:"fit"};}};
   await new Function(...Object.keys(ports),script)(...Object.values(ports))({}, {});
   const expected=decide.get(row.platform,Number(row.authorized),Number(row.quoted),Number(row.committed),Number(row.present)) as {birth:number;rebirth:number};
   expect(births>0,JSON.stringify(row)).toBe(Boolean(expected.birth));
@@ -23,13 +23,13 @@
  db.close();
 });
 
-test("an undersized child is left untouched unless the command explicitly asks for its rebirth",async()=>{
+test("a command asks for the rebirth of an undersized child by itself unless the variable is set to a value that declines it",async()=>{
  const source=ts.createSourceFile("setup.ts",readFileSync(new URL("../🛠️setup.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="rebirthUndersizedDarwinCompilerChildV1");
  if(!fn)throw Error("Rebirth owner required");
  const script=ts.transpileModule(fn.getText(source).replace(/^export /u,"")+";return rebirthUndersizedDarwinCompilerChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
- for(const [env,retired] of [[{},0],[{SEMIO_COMPILER_CHILD_REBIRTH:"1"},0],[{SEMIO_COMPILER_CHILD_REBIRTH:"waiting"},1]] as const){
+ for(const [env,retired] of [[{},1],[{SEMIO_COMPILER_CHILD_REBIRTH:"off"},0],[{SEMIO_COMPILER_CHILD_REBIRTH:"1"},0],[{SEMIO_COMPILER_CHILD_REBIRTH:"waiting"},1]] as const){
   let calls=0;
-  const ports={process:{platform:"darwin",env},compilerChildRebirthModeV1,darwinRustBirthAuthorizedV1:()=>true,requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryFundedDarwinCompilerPlacementV1:()=>({child:{filesystemBytes:1}}),repositoryCommittedDarwinCompilerLaneV1:()=>true,repositorySizedDarwinCompilerChildGeometryV1:()=>({filesystemBytes:2}),decideCompilerChildRebirthV1:()=>"rebirth",withDarwinCompilerParentSetupV1:async()=>{calls++;return {verdict:"busy"};}};
+  const ports={process:{platform:"darwin",env},compilerChildRebirthModeV1,DARWIN_COMPILER_CHILD_REBIRTH_V1:{automaticMilliseconds:0},compilerChildCarryAttemptV1:()=>undefined,compilerChildCarryHostV1:()=>"/host",darwinRustBirthAuthorizedV1:()=>true,requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryFundedDarwinCompilerPlacementV1:()=>({child:{filesystemBytes:1}}),repositoryCommittedDarwinCompilerLaneV1:()=>true,repositorySizedDarwinCompilerChildGeometryV1:()=>({filesystemBytes:2}),decideCompilerChildRebirthV1:()=>"rebirth",withDarwinCompilerParentSetupV1:async()=>{calls++;return {verdict:"busy"};}};
   await new Function(...Object.keys(ports),script)(...Object.values(ports))({}, {});
   expect(calls).toBe(retired);
  }
```
