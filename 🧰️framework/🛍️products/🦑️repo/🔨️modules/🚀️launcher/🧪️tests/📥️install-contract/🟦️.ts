import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {chmodSync,copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,symlinkSync,rmSync,writeFileSync} from "node:fs";
import {delimiter,dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import policy from "../../📥️install/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const launcher=fileURLToPath(new URL("../../",import.meta.url));
const native=join(launcher,"..","🔩️native","🥾️bootstrap");

test("the documented native installer dispatch and fleet routes share the authored launcher mode",()=>{
 const read=(root:string,file:string)=>readFileSync(join(root,file),"utf8"),mode=policy.const.command;
 const shell=read(launcher,"📥️install/🐚️.sh"),ps=read(launcher,"📥️install/🔵️.ps1");
 expect(shell).toContain(`exec bash "$here/../../🔩️native/🥾️bootstrap/🐚️.sh" ${mode} "$@"`);
 expect(ps).toContain(`& $bootstrap -Command ${mode} @PSBoundParameters`);
 expect(ps).toContain(`[string]$${policy.const.destinationOption}`);
 expect(ps.charCodeAt(0)).toBe(0xfeff);
 const nativeShell=read(native,"🐚️.sh"),nativePs=read(native,"🔵️.ps1");
 expect(nativeShell).toContain(`[ "$BOOTSTRAP_COMMAND" = ${mode} ]`);
 expect(nativePs).toContain(`$Command -eq "${mode}"`);
 expect(nativeShell).toContain(policy.const.defaultDirectory.join("/"));
 expect(nativePs).toContain(policy.const.defaultDirectory.join("\\"));
 for(const source of [shell,ps,nativeShell,nativePs])expect(source).not.toMatch(/SEMIO_GO_(?:MIRROR|ROOT)|GOTOOLCHAIN|📥️install[\\/][🐚🔵]/u);
 const fleet=join(launcher,"..","🤝️shared-worktree","🗺️topology","🥾️provision");
 expect(read(fleet,"🐚️.sh")).toContain(`"$WORKTREE/$NATIVE_BOOTSTRAP" ${mode} "$LAUNCHER_BIN"`);
 expect(read(fleet,"🔵️.ps1")).toContain(`(Join-Path $Worktree $NativeBootstrap) ${mode} -Destination $LauncherBin`);
});

for(const platform of ["bash","powershell"] as const){
 const enabled=platform==="bash"?process.platform!=="win32":Boolean(Bun.which(process.platform==="win32"?"powershell.exe":"pwsh"));
 test.skipIf(!enabled)(`the ${platform} entry forwards its destination without parsing or word splitting`,()=>{
  const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifact)throw Error("Owned bootstrap fixture scratch directory required");
  const scratch=mkdtempSync(join(artifact,"launcher-")),database=new Database(":memory:");
  try{
   const name=platform==="bash"?"🐚️.sh":"🔵️.ps1",entry=join(scratch,"🚀️launcher","📥️install",name),target=join(scratch,"🔩️native","🥾️bootstrap",name);
   mkdirSync(dirname(entry),{recursive:true});mkdirSync(dirname(target),{recursive:true});copyFileSync(join(launcher,"📥️install",name),entry);
   writeFileSync(target,platform==="bash"?"printf '%s\\0' \"$@\"\n":"\ufeffparam([string]$Command,[string]$Destination)\n$result=@($Command); if($PSBoundParameters.ContainsKey('Destination')){ $result+=@($Destination) }; ConvertTo-Json -Compress -InputObject $result\n");
   for(const row of fixture.cases){
    const command=platform==="bash"?["bash",entry,...row.arguments]:[process.platform==="win32"?"powershell.exe":"pwsh","-NoProfile","-File",entry,...row.arguments.length?["-Destination",...row.arguments]:[]];
    const result=Bun.spawnSync(command,{cwd:scratch,stderr:"pipe",stdout:"pipe"});
    expect(result.exitCode,result.stderr.toString()).toBe(0);
    const actual=platform==="bash"?result.stdout.toString().split("\0").slice(0,-1):JSON.parse(result.stdout.toString());
    const expected=database.query("select json_insert(json_array(?1), '$[#]', json_extract(?2, '$[0]')) as argv where json_array_length(?2)=1 union all select json_array(?1) where json_array_length(?2)=0").get(policy.const.command,JSON.stringify(row.arguments)) as {argv:string};
    expect(actual).toEqual(row.forwarded);
    expect(actual).toEqual(JSON.parse(expected.argv));
   }
  }finally{database.close();rmSync(scratch,{recursive:true,force:true});}
 });
}


test.skipIf(process.platform==="win32")("cold setup installs through its own seed and leaves the existing launcher intact",()=>{
 const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifact)throw Error("Owned bootstrap fixture scratch directory required");
 const source=readFileSync(join(native,"🐚️.sh"),"utf8");
 const defs=source.slice(source.indexOf("link_user_tool() {"),source.indexOf("#endregion 🔖️RepoBootstrap"));
 for(const row of fixture.recovery){
  const dir=mkdtempSync(join(artifact,"seed-")),bin=join(dir,"launcher"),publicBin=join(dir,"public"),shell=join(dir,"command"),log=join(dir,"calls");
  try{
   mkdirSync(bin);mkdirSync(publicBin);writeFileSync(shell,'#!/bin/sh\nprintf "%s\\n" "$*" >> "$CALLS"\nif [ "$1" = run ] && [ "$2" = repo-mcp:install ]; then exit "$STATUS"; fi\n');chmodSync(shell,0o755);
   symlinkSync(shell,join(bin,"repo"));copyFileSync(shell,join(publicBin,"repo"));
   const script=defs+'\nlog(){ :; }\nverified_repo(){ if [ "$WARM" = 1 ] || [ -f "$CALLS" ]; then printf "%s" "$LOCAL_BIN/repo"; fi; }\ninstall_seed(){ printf "%s" "$1" > "$SEED_PATH"; cp "$TEMPLATE" "$1/repo"; }\nrepo_bootstrap';
   const result=Bun.spawnSync(["bash","-eu","-c",script],{env:{...process.env,TMPDIR:dir,REPO_ROOT:dir,LOCAL_BIN:publicBin,LAUNCHER_BIN:bin,SKIP_REPO_BOOTSTRAP:"0",CALLS:log,WARM:row.warm?"1":"0",STATUS:String(row.installStatus),TEMPLATE:shell,SEED_PATH:join(dir,"seed")}});
   expect(result.exitCode,result.stderr.toString()).toBe(row.installStatus);
   expect(readlinkSync(join(bin,"repo"))).toBe(shell);
   expect(existsSync(join(dir,"seed"))).toBe(row.seedCalls===1);
   if(row.seedCalls){const seed=readFileSync(join(dir,"seed"),"utf8");expect(seed).not.toBe(bin);expect(existsSync(seed)).toBe(false);}
   expect(readFileSync(log,"utf8").split("\n")[0]).toBe("run repo-mcp:install");
  }finally{rmSync(dir,{recursive:true,force:true});}
 }
});

const powershell=Bun.which(process.platform==="win32"?"powershell.exe":"pwsh");
test.skipIf(!powershell)("Windows cold setup preserves the launcher, restores PATH and removes every owned seed",()=>{
 const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifact)throw Error("Owned bootstrap fixture scratch directory required");
 const source=readFileSync(join(native,"🔵️.ps1"),"utf8");
 const scratch=source.slice(source.indexOf("function New-ScratchDirectory"),source.indexOf("function Install-PinnedExecutables"));
 const command=source.slice(source.indexOf("    $cold = [string]::IsNullOrEmpty($bootstrapRepo)"),source.indexOf("    $publicExecutable = & $nodePath $verifier"));
 for(const row of fixture.recovery){
  const dir=mkdtempSync(join(artifact,"ps-seed-")),entry=join(dir,"entry.ps1");
  try{
   writeFileSync(entry,"\ufeff"+scratch+`
$ErrorActionPreference = "Stop"
$repoRoot = $env:FIXTURE_ROOT
$script:LauncherBin = Join-Path $repoRoot "launcher"
$warm = Join-Path $repoRoot "installed.exe"
[IO.File]::WriteAllText($warm,"verified")
$bootstrapRepo = if ($env:WARM -eq "1") { $warm } else { "" }
$env:Path = "initial"
function Write-Step { param($message) }
function Refresh-CurrentProcessPath {}
function Install-LauncherSeed { param($RepoRoot,$Target)
    if ($Target -eq $script:LauncherBin) { throw "occupied launcher" }
    $script:created = $Target
    [IO.File]::WriteAllText((Join-Path $Target "repo.exe"),"seed")
}
function Invoke-RepoCommand { param($FilePath,$ArgumentList,$WorkingDirectory)
    if (($ArgumentList -join " ") -ne "run repo-mcp:install" -or $WorkingDirectory -ne $repoRoot) { throw "wrong install command" }
    if ($env:WARM -ne "1" -and ($env:Path -split ";")[0] -ne (Split-Path -Parent $FilePath)) { throw "wrong child PATH" }
    $script:body = [IO.File]::ReadAllText($FilePath)
    if ($env:STATUS -ne "0") { throw "fixture failed" }
}
$status = 0
try {
`+command+`
} catch {
    if ($_.Exception.Message -ne "fixture failed") { throw }
    $status = [int]$env:STATUS
}
[ordered]@{status=$status; seed=[bool]$script:created; cleaned=(!$script:created -or !(Test-Path -LiteralPath $script:created)); path=$env:Path; body=$script:body} | ConvertTo-Json -Compress
`);
   const run=Bun.spawnSync([powershell!,"-NoProfile","-NonInteractive","-File",entry],{env:{...process.env,TMPDIR:dir,TMP:dir,TEMP:dir,FIXTURE_ROOT:dir,WARM:row.warm?"1":"0",STATUS:String(row.installStatus)}});
   expect(run.exitCode,run.stderr.toString()).toBe(0);
   expect(JSON.parse(run.stdout.toString())).toEqual({status:row.installStatus,seed:row.seedCalls===1,cleaned:true,path:"initial",body:row.warm?"verified":"seed"});
  }finally{rmSync(dir,{recursive:true,force:true});}
 }
});


test("seed compilation locates a provisioned rustup from the managed home or an absolute PATH entry",async()=>{
 const {bootstrapRustupV1}=await import("../../📥️install/🟨️.mjs");
 const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifact)throw Error("Owned bootstrap fixture scratch directory required");
 const dir=mkdtempSync(join(artifact,"rustup-"));
 try{
  const cargo=join(dir,"cargo"),bin=join(dir,"tools"),name=process.platform==="win32"?"rustup.exe":"rustup";
  mkdirSync(bin);writeFileSync(join(bin,name),"fixture",{mode:0o755});
  const search=["","relative",bin].join(delimiter);
  expect(bootstrapRustupV1(cargo,search)).toBe(join(bin,name));
  expect(()=>bootstrapRustupV1(cargo,"relative")).toThrow("rustup");
  mkdirSync(join(cargo,"bin"),{recursive:true});writeFileSync(join(cargo,"bin",name),"fixture",{mode:0o755});
  expect(bootstrapRustupV1(cargo,search)).toBe(join(cargo,"bin",name));
 }finally{rmSync(dir,{recursive:true,force:true});}
});
