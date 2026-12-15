import { expect, test } from "bun:test";
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, realpathSync, readdirSync, readFileSync, readlinkSync, symlinkSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import Ajv from "ajv";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import {createRequire} from "node:module";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import corpus from "./🔣️.json";
import writers from "./rustup-writers.json" with {type:"json"};
import attempts from "./rustup-attempts.json" with {type:"json"};
import {Database} from "bun:sqlite";
import bootstrapSchema from "../../🧬️schema/🔣️.json";
import { readySourceTransientV1 } from "../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts";
import { nativeBootstrapCommandV1 } from "../../🟦️.ts";
import { nativeTemporaryPlanV1, withNativeTemporaryDirectoryV1, type NativeTemporaryPortV1 } from "../../📁️temporary/🟦️.ts";
const semver:{gte(actual:string,required:string):boolean;eq(actual:string,required:string):boolean}=createRequire(import.meta.url)("semver");


const root = findWorkspaceRoot(import.meta.dir);
const bootstrap = readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh"), "utf8");
const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
if (!output) throw Error("Bootstrap toolchain tests require SEMIO_TEST_ARTIFACT_DIR");
const generated = resolve(output, `bt-${process.pid}`);
mkdirSync(generated, { recursive: true });
const pins = resolve(import.meta.dir,"../../🧬️schema/🔣️.json");
const pinnedToolchain = (Bun.TOML.parse(readFileSync(join(root, "rust-toolchain.toml"), "utf8")) as {toolchain: {channel: string; profile?: string; components?: string[]; targets?: string[]}}).toolchain;
const pinnedInstallArguments = ["toolchain", "install", pinnedToolchain.channel, ...(pinnedToolchain.profile ? ["--profile", pinnedToolchain.profile] : []), ...(pinnedToolchain.components ?? []).flatMap(item => ["-c", item]), ...(pinnedToolchain.targets ?? []).flatMap(item => ["-t", item]), "--no-self-update"];
const body = (name: string, next: string) => bootstrap.slice(bootstrap.indexOf(name + "() {"), bootstrap.indexOf(next + "() {"));
const linuxHost = (name: string): string => {
  const directory = join(generated, name);
  mkdirSync(directory, { recursive: true });
  writeFileSync(join(directory, "uname"), '#!/bin/sh\n[ "$1" = "-s" ] && { echo Linux; exit 0; }\nexec /usr/bin/uname "$@"\n', { mode: 0o755 });
  return directory;
};
const withoutCompilers = (name: string, tools: readonly string[]): string => {
  const directory = join(generated, name);
  mkdirSync(directory, { recursive: true });
  for (const tool of tools) {
    const source = ["/usr/bin", "/bin"].map((base) => join(base, tool)).find((candidate) => existsSync(candidate));
    if (source !== undefined && !existsSync(join(directory, tool))) symlinkSync(source, join(directory, tool));
  }
  return directory;
};
const execute = (script: string, env: Record<string, string> = {}) => spawnSync("bash", ["-c", script], { encoding: "utf8", env: { ...process.env, ...env } });
const windowsShell=process.env.SEMIO_TEST_POWERSHELL??(process.platform==="win32"?"powershell.exe":undefined);

test.skipIf(process.platform !== "win32")("pinned downloads verify independent SHA256 vectors without optional PowerShell cmdlets", () => {
  const windows = readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1"), "utf8");
  const start = windows.indexOf("function Save-VerifiedDownload {");
  const download = windows.slice(start, windows.indexOf("\nfunction ", start + 1));
  const script = download + `
function Invoke-WebRequest { param($Uri, $OutFile, [switch]$UseBasicParsing) [IO.File]::WriteAllBytes($OutFile, [Text.Encoding]::UTF8.GetBytes([string]$env:SEMIO_TEST_TEXT)) }
function Get-FileHash { throw 'Optional hash cmdlet must not be required' }
Save-VerifiedDownload -Url 'https://download.invalid/input' -Sha256 $env:SEMIO_TEST_SHA256 -Destination $env:SEMIO_TEST_FILE
`;
  for (const row of corpus.downloads) {
    const file = join(generated, "download-vector.bin");
    expect(bytesToHex(sha256(new TextEncoder().encode(row.text)))).toBe(row.sha256);
    for (const expected of [row.sha256, "0".repeat(64)]) {
      const result = spawnSync("powershell.exe", ["-NoProfile", "-Command", script], { encoding: "utf8", env: { ...process.env, SEMIO_TEST_TEXT: row.text, SEMIO_TEST_SHA256: expected, SEMIO_TEST_FILE: file } });
      expect(result.status === 0, result.stderr).toBe(expected === row.sha256);
      expect(existsSync(file)).toBe(expected === row.sha256);
    }
  }
});

test("native temporary aliases agree with the neutral corpus and independent schema", () => {
  const ajv = new Ajv(), request = ajv.compile(bootstrapSchema.definitions.TemporaryRequest), units = ajv.compile(bootstrapSchema.definitions.TemporaryTargetCodeUnits), plan = ajv.compile(bootstrapSchema.definitions.TemporaryPlan);
  for (const row of corpus.temporary) {
    expect(Boolean(request({ target: row.target, candidates: row.candidates })) && Boolean(units(row.target.split("").map(character => character.charCodeAt(0))))).toBe(row.expected !== null);
    if (row.expected === null) expect(() => nativeTemporaryPlanV1(row.target, row.candidates)).toThrow();
    else {
      const actual = nativeTemporaryPlanV1(row.target, row.candidates);
      expect<unknown>(actual).toEqual(row.expected);
      expect(Boolean(plan(actual))).toBe(true);
    }
  }
});

test("temporary ports fall back to an owned DOS alias and close it after installer failure", () => {
  const events: string[] = [];
  const port: NativeTemporaryPortV1 = {
    realpath: path => path,
    sameDirectory: (first, second) => first === "Z:/" || first === second,
    junction: () => { events.push("junction unavailable"); return undefined; },
    drive: () => { events.push("drive opened"); return { path: "Z:/", close: () => { events.push("drive closed"); } }; },
  };
  expect(() => withNativeTemporaryDirectoryV1({ target: "D:/🎫/generated", candidates: ["C:/ascii"] }, port, path => { expect(path).toBe("Z:/"); throw Error("installer failed"); })).toThrow("installer failed");
  expect(events).toEqual(["junction unavailable", "drive opened", "drive closed"]);
  expect(() => withNativeTemporaryDirectoryV1({ target: "D:/outside", candidates: [], ticket: "D:/ticket" }, port, () => undefined)).toThrow("ticket");
});

test("owned DOS aliases are resolved by exact generated-directory identity before path checks", () => {
  const generated = join("D:/ticket", "🗑️generated");
  const port: NativeTemporaryPortV1 = {
    realpath: path => path,
    sameDirectory: (first, second) => first === second || (first === "Z:/" && second === generated),
    junction: () => undefined,
    drive: () => undefined,
  };
  expect(withNativeTemporaryDirectoryV1({ target: "Z:/", candidates: [], ticket: "D:/ticket" }, port, path => path)).toBe("Z:/");
  expect(() => withNativeTemporaryDirectoryV1({ target: "Y:/", candidates: [], ticket: "D:/ticket" }, port, () => undefined)).toThrow("ticket");
});

test("native setup commands agree with the neutral corpus and independent schema validation", () => {
  const oracle = new Ajv().compile({ type: "array", maxItems: 1, items: bootstrapSchema.definitions.BootstrapCommand });
  for (const row of corpus.commands) {
    expect(Boolean(oracle(row.arguments))).toBe(row.expected !== null);
    if (row.expected === null) expect(() => nativeBootstrapCommandV1(row.arguments)).toThrow();
    else expect<unknown>(nativeBootstrapCommandV1(row.arguments)).toBe(row.expected);
  }
});

test("the Unix Rust profile installs only its compiler and pinned Rust tools", () => {
  const script = body("ensure_rust_profile", "ensure_rust_toolchain") + '\nensure_user_cc() { echo compiler; }\nensure_rust_toolchain() { echo rust; }\nlink_installed_rust() { echo links; }\nensure_rust_profile';
  const result = execute(script);
  expect(result.status, result.stderr).toBe(0);
  expect(result.stdout.trim().split(/\r?\n/u)).toEqual(corpus.rustProfileSteps.unix);
});

test.skipIf(process.platform !== "win32")("the Windows Rust profile installs only its compiler and pinned Rust tools", () => {
  const windows = readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1"), "utf8");
  const start = windows.indexOf("function Install-RustProfile {");
  expect(start).toBeGreaterThan(0);
  const profile = windows.slice(start, windows.indexOf("\nfunction ", start + 1));
  const script = profile + '\nfunction Ensure-CppBuildTools { Write-Output compiler }\nfunction Ensure-Rustup { Write-Output rustup }\nfunction Ensure-RustToolchain { Write-Output rust }\nInstall-RustProfile';
  const result = spawnSync("powershell.exe", ["-NoProfile", "-Command", script], { encoding: "utf8" });
  expect(result.status, result.stderr).toBe(0);
  expect(result.stdout.trim().split(/\r?\n/u)).toEqual(corpus.rustProfileSteps.windows);
  const branch = windows.slice(windows.indexOf('if ($Command -eq "rust")'), windows.indexOf("Set-RepoLocalGitConfig -RepoRoot $repoRoot"));
  expect(branch).toContain("Install-RustProfile");
  expect(branch).toContain("exit 0");
});

test.skipIf(!windowsShell)("Rust setup repairs an installed Visual Studio instance without its required linker", () => {
  const windows = readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1"), "utf8");
  const start = windows.indexOf("function Ensure-CppBuildTools {");
  expect(start).toBeGreaterThan(0);
  const compiler = windows.slice(windows.indexOf("function Get-CppComponentArguments {"), windows.indexOf("function Install-RustProfile {"));
  const oracle = new Ajv().compile(bootstrapSchema.definitions.MsvcPreparation);
  for (const row of corpus.msvc) {
    const script = compiler + `
$script:actions = @()
$script:installed = $${row.installed}
$script:linker = $${row.linker}
function Get-MsvcInstallation { if ($script:installed) { return 'C:\\VS' } }
function Test-MsvcLinker { param($Path) return $script:linker }
function Test-Path { param($LiteralPath, $PathType) return $true }
function Install-CppBuildTools { $script:actions += 'install'; $script:installed = $true; $script:linker = $${row.succeeds} }
function Get-CppBootstrap { return ($env:SEMIO_TEST_CPP_POLICY | ConvertFrom-Json) }
function Get-HostArchitecture { return 'x64' }
function Start-BoundedProcess { param($FilePath, $ArgumentList, $WorkingDirectory) $script:actions += 'modify'; $script:linker = $${row.succeeds}; return @{ ExitCode = 0 } }
\${env:ProgramFiles(x86)} = $env:SEMIO_TEST_MSVC_ROOT
$result = 0
try { Ensure-CppBuildTools } catch { $result = 1 }
$script:actions -join ','
exit $result
`;
    const result = spawnSync(windowsShell!, ["-NoProfile", "-Command", script], { encoding: "utf8", env: { ...process.env, SEMIO_TEST_MSVC_ROOT:generated, SEMIO_TEST_CPP_POLICY: JSON.stringify(bootstrapSchema.definitions.MsvcBootstrap.const) } });
    expect(result.status === 0, result.stderr).toBe(row.succeeds);
    expect(result.stdout.trim()).toBe(row.actions.join(","));
    expect(Boolean(oracle({ installed: row.installed, linker: row.linker, actions: result.stdout.trim() ? result.stdout.trim().split(",") : [] }))).toBe(true);
  }
});

test.skipIf(!windowsShell)("the Windows bootstrap prefers an existing native linker in any Visual Studio instance",()=>{
  const windows=readFileSync(resolve(import.meta.dir,"../../🔵️.ps1"),"utf8");
  const functions=windows.slice(windows.indexOf("function Get-MsvcInstallation {"),windows.indexOf("function Install-RustProfile {"));
  const validate=new Ajv().compile(bootstrapSchema.definitions.MsvcInstanceCase),db=new Database(":memory:");
  try{
    for(const [index,row] of corpus.msvcInstances.entries()){
      expect(validate(row),JSON.stringify(validate.errors)).toBe(true);
      const expected=db.query("SELECT CASE WHEN EXISTS(SELECT 1 FROM json_each(?1) i,json_each(i.value) v WHERE v.value=?2) THEN 'reuse' WHEN json_array_length(?1)>0 THEN 'modify' ELSE 'install' END action").get(JSON.stringify(row.instances),row.arch) as {action:string};
      expect(expected.action).toBe(row.action);
      const instance=(slot:number)=>join(generated,"Visual Studio "+index+"-"+slot);
      const linker=(path:string,arch:string)=>join(path,"VC","Tools","MSVC","14.50","bin","Host"+arch,arch,"link.exe");
      for(const [slot,architectures] of row.instances.entries()){
        for(const arch of architectures){
          const file=linker(instance(slot),arch);
          mkdirSync(join(file,".."),{recursive:true});writeFileSync(file,"test linker");
        }
      }
      const script=functions+`
$ErrorActionPreference = 'Stop'
$script:paths = @((ConvertFrom-Json $env:SEMIO_TEST_INSTANCES).paths | Where-Object { $_ })
$script:action = 'reuse'
$script:arguments = @()
$script:PinsFile = $env:SEMIO_TEST_PINS
$repoRoot = $env:SEMIO_TEST_ROOT
\${env:ProgramFiles(x86)} = $repoRoot
function Get-MsvcInstallation { return $script:paths }
function Get-HostArchitecture { return $env:SEMIO_TEST_ARCH }
function Test-Path { param($LiteralPath, $PathType) if ($LiteralPath -like '*setup.exe') { return $true }; return Microsoft.PowerShell.Management\\Test-Path -LiteralPath $LiteralPath -PathType $PathType }
function Complete-MsvcRepair {
  if ($env:SEMIO_TEST_SUCCEED -eq '1') {
    $script:paths = @($env:SEMIO_TEST_PRIMARY)
    $path = Join-Path $env:SEMIO_TEST_PRIMARY "VC\\Tools\\MSVC\\14.50\\bin\\Host$env:SEMIO_TEST_ARCH\\$env:SEMIO_TEST_ARCH"
    [IO.Directory]::CreateDirectory($path) | Out-Null
    [IO.File]::WriteAllText((Join-Path $path 'link.exe'), 'test linker')
  }
}
function Start-BoundedProcess { param($FilePath, $ArgumentList, $WorkingDirectory) $script:action = 'modify'; $script:arguments = $ArgumentList; Complete-MsvcRepair; return @{ ExitCode = 0 } }
function Install-CppBuildTools { $script:action = 'install'; Complete-MsvcRepair }
$ok = $true
try { Ensure-CppBuildTools } catch { $ok = $false }
@{ ok = $ok; action = $script:action; arguments = $script:arguments } | ConvertTo-Json -Compress
`;
      const result=spawnSync(windowsShell!,["-NoProfile","-Command",script],{encoding:"utf8",env:{...process.env,SEMIO_TEST_INSTANCES:JSON.stringify({paths:row.instances.map((_,slot)=>instance(slot))}),SEMIO_TEST_ARCH:row.arch,SEMIO_TEST_ROOT:generated,SEMIO_TEST_PINS:pins,SEMIO_TEST_PRIMARY:instance(0),SEMIO_TEST_SUCCEED:row.success?"1":"0"}});
      expect(result.status,result.stderr).toBe(0);
      const actual=JSON.parse(result.stdout);
      expect(actual.ok,row.arch+" "+row.action).toBe(row.success);
      expect(actual.action).toBe(expected.action);
      if(row.action==="modify"){
        expect(actual.arguments.slice(0,3)).toEqual(["modify","--installPath",'"'+instance(0)+'"']);
        expect(actual.arguments).toContain(bootstrapSchema.definitions.MsvcBootstrap.const.compilerComponents[row.arch as "x64"|"arm64"]);
      }
    }
  }finally{db.close();}
});

test.skipIf(!windowsShell)("the pinned compiler bootstrapper is verified before its owned ASCII executable launches", () => {
  const windows = readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1"), "utf8");
  const start = windows.indexOf("function Install-CppBuildTools {");
  expect(start).toBeGreaterThan(0);
  const install = windows.slice(windows.indexOf("function Get-CppComponentArguments {"), windows.indexOf("\nfunction ", start + 1));
  for (const fail of [false, true]) {
    const script = install + `
$script:launched = $false
$script:removed = $false
function Get-CppBootstrap { return ($env:SEMIO_TEST_CPP_POLICY | ConvertFrom-Json) }
function Get-HostArchitecture { return $env:SEMIO_TEST_ARCH }
function New-ScratchDirectory { return $env:SEMIO_TEST_MSVC_ROOT }
function Write-Step { param($Message) }
function Save-VerifiedDownload { param($Url, $Sha256, $Destination) if ($env:SEMIO_TEST_FAIL -eq '1') { throw 'checksum failed' }; $script:verification = @{ url = $Url; sha256 = $Sha256; path = $Destination } }
function Start-BoundedProcess { param($FilePath, $ArgumentList, $WorkingDirectory) $script:launched = $true; $script:launch = @{ path = $FilePath; arguments = $ArgumentList }; return @{ ExitCode = [int]$env:SEMIO_TEST_EXIT } }
function Remove-ScratchDirectory { param($Path) $script:removed = $true }
$script:failed = $false
try { Install-CppBuildTools } catch { $script:failed = $true }
@{ launched = $script:launched; removed = $script:removed; failed = $script:failed; verification = $script:verification; launch = $script:launch } | ConvertTo-Json -Compress -Depth 4
`;
    const policy = bootstrapSchema.definitions.MsvcBootstrap.const;
    for (const arch of ["x64","arm64"] as const)for (const code of [0, 3010, 42]) {
    const result = spawnSync(windowsShell!, ["-NoProfile", "-Command", script], { encoding: "utf8", env: { ...process.env, SEMIO_TEST_ARCH:arch, SEMIO_TEST_MSVC_ROOT:generated, SEMIO_TEST_CPP_POLICY: JSON.stringify(policy), SEMIO_TEST_FAIL: fail ? "1" : "0", SEMIO_TEST_EXIT: String(code) } });
    expect(result.status, result.stderr).toBe(0);
    const actual = JSON.parse(result.stdout);
    expect(actual.launched).toBe(!fail);
    expect(actual.removed).toBe(true);
    expect(actual.failed).toBe(fail || !corpus.msvcBootstrap.successCodes.includes(code));
    if (!fail) {
      const path = join(generated, corpus.msvcBootstrap.installer);
      expect(actual.verification).toEqual({ url: policy.url, sha256: policy.sha256, path });
      expect(actual.launch).toEqual({path,arguments:[...corpus.msvcBootstrap.arguments.slice(0,-1),"--add",policy.compilerComponents[arch],...corpus.msvcBootstrap.arguments.slice(-1)]});
    }
    }
  }
});

test("bootstrap version ordering is portable and agrees with the neutral corpus and semver", () => {
  expect(new Ajv().validate({ type: "array", items: { type: "object", required: ["actual", "required", "expected"], properties: { actual: { type: "string" }, required: { type: "string" }, expected: { type: "boolean" } }, additionalProperties: false } }, corpus.versions)).toBe(true);
  for (const row of corpus.versions) {
    expect(semver.gte(row.actual, row.required)).toBe(row.expected);
    const result = execute(body("version_at_least", "ensure_uv") + '\nsort() { return 2; }\nversion_at_least "$ACTUAL" "$REQUIRED"', { ACTUAL: row.actual, REQUIRED: row.required });
    expect(result.status === 0, JSON.stringify(row)).toBe(row.expected);
  }
});

test("Linux native packages include compiler and ICU development inputs", () => {
  for (const row of corpus.linuxPackages) {
    const result = execute(body("linux_toolchain_packages", "install_linux_packages") + '\nlinux_toolchain_packages "$MANAGER"', { MANAGER: row.manager });
    expect(result.status).toBe(0);
    for (const required of row.required) expect(result.stdout.trim().split("\n")).toContain(required);
  }
});

test("concurrent native Rust setup processes serialize the same physical Rustup home",async()=>{
  const windows=process.platform==="win32",shared=join(generated,"rust-writers"),receipt=join(shared,"events"),release=join(shared,"release"),entered=join(shared,"entered"),home=join(shared,"rustup"),alias=join(shared,"alias");
  mkdirSync(home,{recursive:true});
  writeFileSync(join(home,bootstrapSchema.definitions.RustupInstallation.const.lockFile),"",{mode:0o444});
  symlinkSync(home,alias,windows?"junction":"dir");
  const script=body("pin_field","host_pin")+body("ensure_rust_toolchain","ensure_node")+`
log() { :; }
rustup() {
  if [ "$1" = "--version" ]; then printf 'rustup %s (fixture)\\n' "$(pin_field "$(host_pin rustup)" version)"; return 0; fi
  if [ "$1 $2" = "show active-toolchain" ]; then return 1; fi
  printf 'start %s\\n' "$ID" >> "$EVENTS"
  if [ "$ID" = "${writers.first}" ]; then
    while [ ! -f "$RELEASE" ]; do sleep .03; done
  fi
  printf 'end %s\\n' "$ID" >> "$EVENTS"
}
touch "$ENTERED/$ID"
ensure_rust_toolchain
`;
  const ps=readFileSync(resolve(import.meta.dir,"../../🔵️.ps1"),"utf8");
  const native=ps.slice(ps.indexOf("function Invoke-WithRustupInstallLock"),ps.indexOf("function Get-MsvcInstallation"))+`
$ErrorActionPreference = "Stop"
$script:PinsFile = $env:PINS_FILE
function Ensure-Directory { param($Path) [IO.Directory]::CreateDirectory($Path) | Out-Null }
function Get-FirstCommandPath { return "rustup.exe" }
function Get-CommandPathOrThrow { return "rustup.exe" }
function Invoke-RustupCommandUnderLock {
  [IO.File]::AppendAllText($env:EVENTS, "start " + $env:ID + [Environment]::NewLine)
  if ($env:ID -eq "${writers.first}") {
    while (-not [IO.File]::Exists($env:RELEASE)) { Start-Sleep -Milliseconds 30 }
  }
  [IO.File]::AppendAllText($env:EVENTS, "end " + $env:ID + [Environment]::NewLine)
}
[IO.File]::WriteAllText((Join-Path $env:ENTERED $env:ID), "")
Ensure-RustToolchain -repoRoot $env:REPO_ROOT
`;
  mkdirSync(entered);
  const shortPins=join(shared,"short.json");
  writeFileSync(shortPins,JSON.stringify({definitions:{RustupInstallation:{const:{...bootstrapSchema.definitions.RustupInstallation.const,lockWaitSeconds:String(writers.timeoutSeconds)}}}}));
  const shell=windows?"powershell.exe":"bash",args=windows?["-NoProfile","-EncodedCommand",Buffer.from(native,"utf16le").toString("base64")]:["-c",script];
  const start=(id:string,policy=pins)=>spawn(shell,args,{stdio:["ignore","ignore","pipe"],env:{...process.env,ID:id,EVENTS:receipt,RELEASE:release,ENTERED:entered,REPO_ROOT:root,PINS_FILE:policy,CARGO_HOME:join(shared,"cargo"),RUSTUP_HOME:id===writers.first?home:alias}});
  const until=async(probe:()=>boolean)=>{for(let count=0;count<300;count++){if(probe())return;await Bun.sleep(20);}throw Error("Fixture installer did not advance");};
  const settled=(child:ReturnType<typeof start>)=>new Promise<number|null>(done=>child.once("exit",done));
  const first=start(writers.first),firstDone=settled(first);let secondDone:Promise<number|null>|undefined;
  try{
    await until(()=>existsSync(receipt));
    const waiting=performance.now();
    expect(await settled(start(writers.timed,shortPins))).toBe(1);
    expect(performance.now()-waiting).toBeGreaterThanOrEqual(writers.timeoutSeconds*1000-100);
    secondDone=settled(start(writers.second));await until(()=>existsSync(join(entered,writers.second)));
    await Bun.sleep(150);
    expect(readFileSync(receipt,"utf8").trim().split(/\r?\n/u)).toEqual(writers.events.slice(0,1));
  }finally{writeFileSync(release,"");expect(await firstDone).toBe(0);if(secondDone)expect(await secondDone).toBe(0);}
  const db=new Database(":memory:");
  try{expect(db.query("select value from json_each(?1) order by key").all(JSON.stringify(readFileSync(receipt,"utf8").trim().split(/\r?\n/u)))).toEqual(writers.events.map(value=>({value})));}finally{db.close();}
},20000);

test.skipIf(process.platform==="win32")("an installer keeps the native Unix lock if its bootstrap shells exit and a waiter times out",async()=>{
  const shared=join(generated,"rust-inherited-lock"),home=join(shared,"rustup"),cargo=join(shared,"cargo"),bin=join(cargo,"bin"),localPins=join(shared,"pins.json"),entered=join(shared,"entered"),release=join(shared,"release"),done=join(shared,"done");
  mkdirSync(bin,{recursive:true});
  const policy={...bootstrapSchema.definitions.RustupInstallation.const,lockWaitSeconds:String(writers.timeoutSeconds)};
  writeFileSync(localPins,JSON.stringify({RustupInstallation:{const:policy}}));
  writeFileSync(join(bin,"rustup"),`#!/usr/bin/env bash
if [ "$ID" != "${writers.first}" ]; then exit 0; fi
printf '%s %s\\n' "$$" "$PPID" > "$ENTERED.pending"
mv "$ENTERED.pending" "$ENTERED"
while [ ! -f "$RELEASE" ]; do sleep .03; done
touch "$DONE"
`,{mode:0o755});
  const script=body("pin_field","host_pin")+body("ensure_rust_toolchain","ensure_node")+`\nlog() { :; }\nensure_rust_toolchain\n`;
  const env={...process.env,REPO_ROOT:root,PINS_FILE:localPins,CARGO_HOME:cargo,RUSTUP_HOME:home,ENTERED:entered,RELEASE:release,DONE:done};
  const start=(id:string)=>spawn("bash",["-c",script],{stdio:["ignore","ignore","ignore"],env:{...env,ID:id}});
  const until=async(probe:()=>boolean)=>{for(let count=0;count<250;count++){if(probe())return;await Bun.sleep(20);}throw Error("Fixture installer did not advance");};
  const settled=(child:ReturnType<typeof start>)=>new Promise<number|null>(resolve=>child.once("exit",resolve));
  const first=start(writers.first),firstDone=settled(first);
  let installer=0;
  try{
    await until(()=>existsSync(entered));
    const [owned,parent]=readFileSync(entered,"utf8").trim().split(/\s+/u).map(Number);
    installer=owned!;
    expect(installer).toBeGreaterThan(1);
    expect(parent).toBeGreaterThan(1);
    first.kill("SIGKILL");
    await firstDone;
    if(parent!==first.pid&&parent!==process.pid)process.kill(parent!,"SIGKILL");
    expect(()=>process.kill(installer,0)).not.toThrow();
    const started=performance.now();
    expect(await settled(start(writers.second))).toBe(1);
    expect(performance.now()-started).toBeGreaterThanOrEqual(writers.timeoutSeconds*1000-100);
  }finally{writeFileSync(release,"");}
  await until(()=>existsSync(done));
  if(installer>0)await until(()=>{try{process.kill(installer,0);return false;}catch{return true;}});
  expect(await settled(start(writers.second))).toBe(0);
},20000);

test("Rust bootstrap keeps shell profiles untouched", () => {
  const installer = join(generated, "rustup-init"), args = join(generated, "args.txt"), toolchainArgs = join(generated, "toolchain-args.txt");
  writeFileSync(installer, '#!/usr/bin/env bash\nprintf "%s\\n" "$@" > "$SEMIO_TEST_ARGUMENTS"\n');
  const script = body("pin_field","host_pin") + body("ensure_rust_toolchain", "ensure_node") + `
log() { :; }
host_pin() { printf "{}"; }
fetch_pinned() { cp "$SEMIO_TEST_INSTALLER" "$2"; }
command() { if [ "$1" = "-v" ] && [ "$2" = rustup ]; then return 1; fi; builtin command "$@"; }
rustup() { printf "%s\\n" "$@" > "$SEMIO_TEST_TOOLCHAIN_ARGUMENTS"; }
ensure_rust_toolchain
`;
  const result = execute(script, { REPO_ROOT: root, PINS_FILE:pins, CARGO_HOME: join(generated, "cargo"), RUSTUP_HOME: join(generated, "rustup"), TMPDIR: generated, SEMIO_TEST_INSTALLER: installer, SEMIO_TEST_ARGUMENTS: args, SEMIO_TEST_TOOLCHAIN_ARGUMENTS: toolchainArgs });
  expect(result.status, result.stderr).toBe(0);
  const actual = readFileSync(args, "utf8").trim().split("\n");
  for (const argument of corpus.rustupRequiredArguments) expect(actual).toContain(argument);
  expect(readFileSync(toolchainArgs, "utf8").trim().split("\n")).toEqual(pinnedInstallArguments);
  expect(bootstrap).toContain("unset RUSTUP_TOOLCHAIN");
});

test("Rust bootstrap installs the pinned toolchain by name, so a machine without a rustup default never has to choose one", () => {
  const script = body("rust_toolchain_install_arguments", "install_rustup_toolchain_with_receipt") + `
log() { printf '%s\\n' "$*" >&2; }
cd "$REPO_ROOT" || exit 117
rust_toolchain_install_arguments
`;
  const result = execute(script, { REPO_ROOT: root });
  expect(result.status, result.stderr).toBe(0);
  expect(result.stdout.trim().split("\n")).toEqual(pinnedInstallArguments);
  expect(bootstrap).toContain('rustup "${install[@]}"');
  expect(bootstrap).not.toContain("rustup toolchain install --no-self-update");
});

test("Rust bootstrap waits on a checkout that has no toolchain file yet and names it as a source-level fault", () => {
  const empty = join(generated, "no-toolchain-file");
  mkdirSync(empty, { recursive: true });
  const script = body("rust_toolchain_install_arguments", "install_rustup_toolchain_with_receipt") + `
log() { printf '%s\\n' "$*" >&2; }
rustup() { echo "rustup must not run" >&2; return 99; }
cd "$REPO_ROOT" || exit 117
rust_toolchain_install_arguments
`;
  const result = execute(script, { REPO_ROOT: empty });
  expect(result.status).toBe(1);
  expect(result.stdout).toBe("");
  expect(result.stderr).toContain("ENOENT: no such file or directory, stat '");
  expect(result.stderr).not.toContain("must not run");
  expect(readySourceTransientV1([result.stderr.trim().split("\n")[0]!], realpathSync(empty))).toBe(true);
});

test("Rust bootstrap replaces an installed rustup whose version is not the pin, and keeps one that is",()=>{
 for(const [index,row] of corpus.rustupVersionRows.entries()){
  const installer=join(generated,"rustup-init-"+index),marker=join(generated,"reinstalled-"+index);
  writeFileSync(installer,'#!/usr/bin/env bash\n: > "$SEMIO_TEST_MARKER"\n');
  const script=body("pin_field","host_pin")+body("ensure_rust_toolchain","ensure_node")+`
log() { :; }
host_pin() { printf '{"version":"%s"}' "$SEMIO_TEST_PIN"; }
fetch_pinned() { cp "$SEMIO_TEST_INSTALLER" "$2"; }
command() { if [ "$1" = "-v" ] && [ "$2" = rustup ]; then [ -n "$SEMIO_TEST_FOUND" ]; return; fi; builtin command "$@"; }
rustup() { if [ "$1" = "--version" ]; then printf 'rustup %s (28d1352db 2026-03-05)\\n' "$SEMIO_TEST_FOUND"; fi; }
ensure_rust_toolchain
`;
  const result=execute(script,{REPO_ROOT:root,PINS_FILE:pins,CARGO_HOME:join(generated,"cargo-"+index),RUSTUP_HOME:join(generated,"rustup-"+index),TMPDIR:generated,SEMIO_TEST_INSTALLER:installer,SEMIO_TEST_MARKER:marker,SEMIO_TEST_FOUND:row.found,SEMIO_TEST_PIN:row.pin});
  expect(result.status,result.stderr).toBe(0);
  expect(existsSync(marker),JSON.stringify(row)).toBe(row.reinstall);
  const oracle=row.found===""||(row.pin!==""&&!semver.eq(row.found,row.pin));
  expect(oracle,JSON.stringify(row)).toBe(row.reinstall);
 }
});

test("a failed rustup replacement keeps a working installed rustup and fails when none is installed",()=>{
 for(const [index,row] of corpus.rustupReplacementFailureRows.entries()){
  const installer=join(generated,"init-fail-"+index),marker=join(generated,"attempted-fail-"+index);
  writeFileSync(installer,'#!/usr/bin/env bash\n: > "$SEMIO_TEST_MARKER"\nexit 1\n');
  const script=body("pin_field","host_pin")+body("ensure_rust_toolchain","ensure_node")+`
log() { printf '%s\\n' "$*" >&2; }
host_pin() { printf '{"version":"%s"}' "$SEMIO_TEST_PIN"; }
fetch_pinned() { cp "$SEMIO_TEST_INSTALLER" "$2"; }
command() { if [ "$1" = "-v" ] && [ "$2" = rustup ]; then [ -n "$SEMIO_TEST_FOUND" ]; return; fi; builtin command "$@"; }
rustup() { if [ "$1" = "--version" ]; then printf 'rustup %s (28d1352db 2026-03-05)\\n' "$SEMIO_TEST_FOUND"; fi; }
install_rustup_toolchain_with_receipt() { :; }
ensure_rust_toolchain
`;
  const result=execute(script,{REPO_ROOT:root,PINS_FILE:pins,CARGO_HOME:join(generated,"cargo-fail-"+index),RUSTUP_HOME:join(generated,"rustup-fail-"+index),TMPDIR:generated,SEMIO_TEST_INSTALLER:installer,SEMIO_TEST_MARKER:marker,SEMIO_TEST_FOUND:row.found,SEMIO_TEST_PIN:row.pin});
  expect(existsSync(marker),JSON.stringify(row)).toBe(true);
  expect(result.status===0,result.stderr).toBe(row.found!=="");
  if(row.found!=="") expect(result.stderr).toContain("bleibt bestehen");
 }
});

test("the Windows bootstrap reads the installed rustup version with the same decision as the shell table",()=>{
 const windows=readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1"),"utf8"),match=/-replace '([^']+)', '\$1'\)/u.exec(windows.slice(windows.indexOf("function Ensure-RustupUnderLock")));
 expect(match).not.toBeNull();
 const pattern=new RegExp(match![1]!,"u");
 for(const row of corpus.rustupVersionRows.filter(entry=>entry.found!=="")){
  const line=`rustup ${row.found} (28d1352db 2026-03-05)`,parsed=line.replace(pattern,"$1");
  expect(parsed,line).toBe(row.found);
  expect(row.pin!==""&&parsed!==row.pin,JSON.stringify(row)).toBe(row.reinstall);
 }
});

test.skipIf(process.platform!=="win32")("the Windows child inherits the native lock across bootstrap process death",async()=>{
  const directory=join(generated,"rustup-inherited"),home=join(directory,"rustup"),cargo=join(directory,"cargo"),program=join(directory,"fixture.exe"),entered=join(directory,"entered"),release=join(directory,"release"),done=join(directory,"done"),shortPins=join(directory,"short.json");
  mkdirSync(directory,{recursive:true});
  const policy={...bootstrapSchema.definitions.RustupInstallation.const,lockWaitSeconds:String(writers.timeoutSeconds)};
  writeFileSync(shortPins,JSON.stringify({definitions:{RustupInstallation:{const:policy}}}));
  const source=`using System;using System.Diagnostics;using System.IO;using System.Threading;
public static class Fixture {
 public static int Main(string[] args) {
  if (Environment.GetEnvironmentVariable("ID") != "${writers.first}") return 0;
  var entered = Environment.GetEnvironmentVariable("ENTERED");
  File.WriteAllText(entered + ".pending", Process.GetCurrentProcess().Id.ToString());
  File.Move(entered + ".pending", entered);
  while (!File.Exists(Environment.GetEnvironmentVariable("RELEASE"))) Thread.Sleep(20);
  File.WriteAllText(Environment.GetEnvironmentVariable("DONE"), String.Join(" ", args));
  return 0;
 }
}`;
  const encode=(value:string)=>Buffer.from(value,"utf16le").toString("base64");
  const compile=spawnSync("powershell.exe",["-NoProfile","-EncodedCommand",encode('$ErrorActionPreference="Stop"; Add-Type -TypeDefinition $env:TEST_SOURCE -OutputAssembly $env:TEST_PROGRAM -OutputType ConsoleApplication')],{encoding:"utf8",env:{...process.env,TEST_SOURCE:source,TEST_PROGRAM:program}});
  expect(compile.status,compile.stderr).toBe(0);
  const ps=readFileSync(resolve(import.meta.dir,"../../🔵️.ps1"),"utf8");
  const native=ps.slice(ps.indexOf("function Invoke-WithRustupInstallLock"),ps.indexOf("function Get-MsvcInstallation"))+`
$ErrorActionPreference = "Stop"
$script:PinsFile = $env:PINS_FILE
function Ensure-Directory { param($Path) [IO.Directory]::CreateDirectory($Path) | Out-Null }
function Get-FirstCommandPath { return $env:TEST_PROGRAM }
function Get-CommandPathOrThrow { return $env:TEST_PROGRAM }
Ensure-RustToolchain -repoRoot $env:REPO_ROOT
`;
  const start=(id:string,file=pins)=>spawn("powershell.exe",["-NoProfile","-EncodedCommand",encode(native)],{stdio:"ignore",env:{...process.env,ID:id,REPO_ROOT:root,PINS_FILE:file,TEST_PROGRAM:program,CARGO_HOME:cargo,RUSTUP_HOME:home,ENTERED:entered,RELEASE:release,DONE:done}});
  const settled=(child:ReturnType<typeof start>)=>new Promise<number|null>(resolve=>child.once("exit",resolve));
  const until=async(probe:()=>boolean)=>{for(let count=0;count<650;count++){if(probe())return;await Bun.sleep(20);}throw Error("Fixture installer did not advance");};
  const first=start(writers.first),firstDone=settled(first);
  let original=0;
  try{
    await until(()=>existsSync(entered));
    original=Number(readFileSync(entered,"utf8"));expect(original).toBeGreaterThan(1);
    first.kill("SIGKILL");await firstDone;expect(()=>process.kill(original,0)).not.toThrow();
    const waiting=performance.now();
    expect(await settled(start(writers.timed,shortPins))).toBe(1);
    expect(performance.now()-waiting).toBeGreaterThanOrEqual(writers.timeoutSeconds*1000-100);
  }finally{writeFileSync(release,"");}
  await until(()=>existsSync(done));
  expect(readFileSync(done,"utf8").trim().split(/\s+/u)).toEqual(pinnedInstallArguments);
  expect(await settled(start(writers.second))).toBe(0);
},45000);

test("Windows Rust bootstrap keeps profiles and the pinned installer untouched", () => {
  const windows = readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1"), "utf8");
  const native = readFileSync(resolve(import.meta.dir,"../../🦀️rustup/🔷️.cs"),"utf8");
  const installer = native.match(/bootstrap \? "([^"]+)"/u)?.[1]?.split(/\s+/u);
  expect(installer).toBeDefined();
  for (const argument of corpus.rustupRequiredArguments) expect(installer).toContain(argument);
  expect(windows).toContain("Remove-Item Env:RUSTUP_TOOLCHAIN -ErrorAction SilentlyContinue");
  expect(native).toContain('String.IsNullOrEmpty(retire) ? install : "toolchain uninstall "');
  expect(windows).toContain("Get-RustToolchainInstallArguments -repoRoot $repoRoot");
  expect(windows).not.toContain('"toolchain install --no-self-update"');
  expect(windows).toContain('Get-FirstCommandPath @("uvx.exe")');
  expect(windows).toContain(".definitions.WindowsNodeInstallation.const");
  expect(windows).toContain("Join-Path $Directory $Policy.npm");
  expect(windows).toContain("Test-PinnedNodeDirectory $candidate $asset.version $policy");
  expect(windows).toContain("[IO.Directory]::Move($candidate, $destination)");
  expect(windows).toContain("Test-PinnedNodeDirectory $destination $asset.version $policy");
  expect(windows).toContain("@($script:VerifiedRepoDirectory, $script:VerifiedNodeDirectory, $machinePath, $userPath)");
  expect(windows).toContain("Split-Path -Parent $uvFound");

});

test("container graphics has a Vulkan loader and software ICD", () => {
  const dockerfile = readFileSync(join(root, ".devcontainer/Dockerfile"), "utf8");
  const install = dockerfile.match(/RUN apt-get\b[^\n]*\bupdate\b[\s\\]*&&\s*apt-get\b[^\n]*\binstall -y --no-install-recommends([\s\S]*?)&&\s*apt-get clean/u)?.[1];
  expect(install).toBeDefined();
  const packages = install!.replaceAll("\\", "").split(/\s+/u).filter(Boolean);
  for (const required of corpus.imageRequiredPackages) {
    expect(packages).toContain(required);
    expect(new Ajv().validate({ type: "array", contains: { const: required } }, packages)).toBe(true);
  }
});

test("container dependency projections stay on the Source filesystem", () => {
  const source = readFileSync(join(root, ".devcontainer/devcontainer.json"), "utf8");
  const config = Bun.JSONC.parse(source);
  if(!config||typeof config!=="object"||!("mounts" in config)||!Array.isArray(config.mounts)||!config.mounts.every(value=>typeof value==="string")||!("onCreateCommand" in config)||(typeof config.onCreateCommand!=="string"&&(!Array.isArray(config.onCreateCommand)||!config.onCreateCommand.every(value=>typeof value==="string")))||!("workspaceFolder" in config)||typeof config.workspaceFolder!=="string")throw Error("Declared Source projection configuration required");
  expect(config).toEqual(JSON.parse(source));
  const fixture = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🐳️containers/🧪️tests/🧫️fixtures/🚀️runtime-bootstrap/🔣️.json"), "utf8"));
  const schema = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🐳️containers/🧬️schema/🔣️.json"), "utf8"));
  expect(new Ajv().validate(schema.$defs.SourceDependencyProjection, { sourceEndpointBasename: fixture.sourceEndpointBasename })).toBe(true);
  const targets = config.mounts.map((mount: string) => Object.fromEntries(mount.split(",").map(pair => pair.split("=")))).map((mount: Record<string, string>) => mount.target);
  for (const target of targets) {
    const basename = target.split("/").at(-1);
    expect(basename).not.toBe(fixture.sourceEndpointBasename);
    expect(new Ajv().validate({ not: { const: fixture.sourceEndpointBasename } }, basename)).toBe(true);
  }
  expect(config.onCreateCommand).not.toContain(config.workspaceFolder + "/" + fixture.sourceEndpointBasename);
});

test("user-local pkg-config matches the neutral corpus without a system package", () => {
  expect(new Ajv().validate({type:"object", required:["version","modversion","cflags","libs","prefix","libsOnlyL","libsOnlyLdir","cflagsOnlyI","definedPrefix"], properties:{version:{type:"string"}, modversion:{type:"string"}, cflags:{type:"string"}, libs:{type:"string"}, prefix:{type:"string"}, libsOnlyL:{type:"string"}, libsOnlyLdir:{type:"string"}, cflagsOnlyI:{type:"string"}, definedPrefix:{type:"string"}}, additionalProperties:false}, corpus.pkgConfig)).toBe(true);
  const start = bootstrap.indexOf("cat > \"$LOCAL_BIN/pkg-config\" <<'EOF'\n");
  const end = bootstrap.indexOf("\nEOF\n  chmod 755 \"$LOCAL_BIN/pkg-config\"", start);
  expect(start).toBeGreaterThan(0);
  expect(end).toBeGreaterThan(start);
  const script = join(generated, "pkg-config");
  writeFileSync(script, bootstrap.slice(start + "cat > \"$LOCAL_BIN/pkg-config\" <<'EOF'\n".length, end) + "\n", {mode:0o755});
  const tree = join(generated, "pc");
  mkdirSync(tree, {recursive:true});
  writeFileSync(join(tree, "base.pc"), "prefix=/opt/base\nName: Base\nVersion: 1.0.0\nCflags: -I${prefix}/include\nLibs: -L${prefix}/lib -lbase\n");
  writeFileSync(join(tree, "demo.pc"), "prefix=/opt/demo\nlibdir=${prefix}/lib\nName: Demo\nVersion: 1.2.3\nRequires: base\nCflags: -I${prefix}/include\nLibs: -L${libdir} -ldemo\n");
  const run = (args: string[]) => spawnSync(script, args, {encoding:"utf8", env:{...process.env, PKG_CONFIG_LIBDIR: tree, PKG_CONFIG_PATH: ""}});
  expect(run(["--version"]).stdout.trim()).toBe(corpus.pkgConfig.version);
  expect(run(["--modversion", "demo"]).stdout.trim()).toBe(corpus.pkgConfig.modversion);
  expect(run(["--cflags", "demo"]).stdout.trim()).toBe(corpus.pkgConfig.cflags);
  expect(run(["--libs", "demo"]).stdout.trim()).toBe(corpus.pkgConfig.libs);
  expect(run(["--variable=prefix", "demo"]).stdout.trim()).toBe(corpus.pkgConfig.prefix);
  expect(run(["--exists", "demo"]).status).toBe(0);
  expect(run(["--exists", "missing"]).status).not.toBe(0);
  writeFileSync(join(tree, "newer.pc"), "Name: Newer\nVersion: 2.0.0\nRequires: base >= 2\nLibs: -lnewer\n");
  writeFileSync(join(tree, "older.pc"), "Name: Older\nVersion: 1.0.0\nRequires: base >= 1.0, base = 1.0.0\nLibs: -lolder\n");
  expect(run(["--exists", "newer"]).status).not.toBe(0);
  expect(run(["--exists", "older"]).status).toBe(0);
  expect(run(["--libs", "older"]).stdout.trim()).toBe("-L/opt/base/lib -lbase -lolder");
  writeFileSync(join(tree, "multi.pc"), "Name: Multi\nVersion: 1\nCflags.private: -DPRIVATE\nCflags: -I/opt/multi/include\nCflags: -DMULTI\nLibs: -L/opt/multi/lib\nLibs: -lmulti\nLibs.private: -lmultiprivate\n");
  expect(run(["--cflags", "multi"]).stdout.trim()).toBe("-I/opt/multi/include -DMULTI");
  expect(run(["--libs", "multi"]).stdout.trim()).toBe("-L/opt/multi/lib -lmulti");
  expect(run(["--static", "--cflags", "multi"]).stdout.trim()).toBe("-DPRIVATE -I/opt/multi/include -DMULTI");
  expect(run(["--static", "--libs", "multi"]).stdout.trim()).toBe("-L/opt/multi/lib -lmulti -lmultiprivate");


  writeFileSync(join(tree, "shared.pc"), "Name: Shared\nVersion: 1.0.0\nRequires.private: missingprivate\nCflags: -I/opt/shared/include\nLibs: -L/opt/shared/lib -lshared\nLibs.private: -lprivate\n");
  expect(run(["--exists", "shared"]).status).toBe(0);
  expect(run(["--cflags", "shared"]).stdout.trim()).toBe("-I/opt/shared/include");
  expect(run(["--libs", "shared"]).stdout.trim()).toBe("-L/opt/shared/lib -lshared");
  expect(run(["--static", "--exists", "shared"]).status).not.toBe(0);
  writeFileSync(join(tree, "missingprivate.pc"), "Name: MissingPrivate\nVersion: 1.0.0\nLibs: -lmissingprivate\n");
  expect(run(["--static", "--exists", "shared"]).status).toBe(0);
  expect(run(["--static", "--libs", "shared"]).stdout.trim()).toBe("-lmissingprivate -L/opt/shared/lib -lshared -lprivate");
  expect(run(["--libs", "shared"]).stdout.trim()).toBe("-L/opt/shared/lib -lshared");

  expect(readFileSync(script, "utf8")).toContain("/usr/lib/x86_64-linux-gnu/pkgconfig");
  expect(readFileSync(script, "utf8")).toContain("/usr/lib/aarch64-linux-gnu/pkgconfig");
  expect(readFileSync(script, "utf8")).toContain("/usr/local/lib/pkgconfig");
  expect(readFileSync(script, "utf8")).toContain("/opt/homebrew/lib/pkgconfig");

  expect(run(["--print-errors", "--short-errors", "--exists", "demo"]).status).toBe(0);
  expect(run(["--libs-only-l", "demo"]).stdout.trim()).toBe(corpus.pkgConfig.libsOnlyL);
  expect(run(["--libs-only-L", "demo"]).stdout.trim()).toBe(corpus.pkgConfig.libsOnlyLdir);
  expect(run(["--cflags-only-I", "demo"]).stdout.trim()).toBe(corpus.pkgConfig.cflagsOnlyI);
  expect(run(["--define-variable=prefix=" + corpus.pkgConfig.definedPrefix, "--variable=prefix", "demo"]).stdout.trim()).toBe(corpus.pkgConfig.definedPrefix);
  expect(bootstrap).toContain("sudo -n \"$@\"");
  expect(bootstrap).toContain("ensure_user_cc");
  expect(bootstrap).toContain("host_pin zig");
  const pkgHome = join(generated, "pkg-home");
  const pkgBin = join(generated, "pkg-bin");
  const pkgSystem = join(generated, "pkg-system");
  mkdirSync(pkgBin, {recursive: true});
  mkdirSync(pkgSystem, {recursive: true});
  writeFileSync(join(pkgBin, "pkg-config"), "#!/bin/sh\nif [ \"$1\" = --version ]; then printf '0.0.0\\n'; exit 0; fi\nexit 1\n", {mode: 0o755});
  const pkgBody = body("ensure_user_pkg_config", "report_missing_tools") + "\nensure_user_pkg_config\n";
  const refreshedPkg = execute(pkgBody, {HOME: pkgHome, LOCAL_BIN: pkgBin, PATH: `${pkgBin}:/usr/bin:/bin`});
  expect(refreshedPkg.status, refreshedPkg.stderr).toBe(0);
  expect(spawnSync(join(pkgBin, "pkg-config"), ["--version"], {encoding: "utf8"}).stdout.trim()).toBe(corpus.pkgConfig.version);
  writeFileSync(join(pkgSystem, "pkg-config"), "#!/bin/sh\nprintf '1.8.1\\n'\n", {mode: 0o755});
  const keptSystem = execute(pkgBody, {HOME: pkgHome, LOCAL_BIN: join(generated, "pkg-empty"), PATH: `${pkgSystem}:/usr/bin:/bin`});
  expect(keptSystem.status, keptSystem.stderr).toBe(0);
  expect(existsSync(join(generated, "pkg-empty", "pkg-config"))).toBe(false);
  const current = join(generated, "pkg-current");
  mkdirSync(current, {recursive: true});
  writeFileSync(join(current, "pkg-config"), "#!/bin/sh\nprintf '0.7.0\\n'\n# kept\n", {mode: 0o755});
  const keptCurrent = execute(pkgBody, {HOME: pkgHome, LOCAL_BIN: current, PATH: `${current}:/usr/bin:/bin`});
  expect(keptCurrent.status, keptCurrent.stderr).toBe(0);
  expect(readFileSync(join(current, "pkg-config"), "utf8")).toContain("# kept");
  const stale = join(generated, "pkg-stale");
  mkdirSync(stale, {recursive: true});
  writeFileSync(join(stale, "pkg-config"), "#!/bin/sh\nprintf '0.6.0\\n'\n# stale\n", {mode: 0o755});
  const replaced = execute(pkgBody, {HOME: pkgHome, LOCAL_BIN: stale, PATH: `${stale}:/usr/bin:/bin`});
  expect(replaced.status, replaced.stderr).toBe(0);
  expect(readFileSync(join(stale, "pkg-config"), "utf8")).not.toContain("# stale");
  expect(spawnSync(join(stale, "pkg-config"), ["--version"], {encoding: "utf8"}).stdout.trim()).toBe(corpus.pkgConfig.version);

});

test("user tools are linked into the local bin and musl glibc pins are refused", () => {
  const start = bootstrap.indexOf("link_user_tool() {");
  const end = bootstrap.indexOf("\nensure_launcher() {", start);
  expect(start).toBeGreaterThan(0);
  expect(end).toBeGreaterThan(start);
  const bin = join(generated, "bin"), source = join(generated, "repo");
  mkdirSync(bin, {recursive: true});
  writeFileSync(source, "#!/bin/sh\nprintf linked\\n\n", {mode: 0o755});
  const result = execute(bootstrap.slice(start, end) + `\nLOCAL_BIN="$BIN"\nlink_user_tool "$SOURCE" repo\nlink_user_tool "$MISSING" cargo\n`, {BIN: bin, SOURCE: source, MISSING: join(generated, "missing")});
  expect(result.status, result.stderr).toBe(0);
  expect(readFileSync(join(bin, "repo"), "utf8")).toContain("linked");
  expect(existsSync(join(bin, "cargo"))).toBe(false);
  const main = bootstrap.slice(bootstrap.indexOf("#region 🔖️Main"));
  expect(main.indexOf("host_is_musl")).toBeLessThan(main.indexOf("ensure_native_toolchain"));
  expect(main).toContain("exit 1");
  expect(bootstrap).toContain('link_user_tool "$CARGO_HOME/bin/rustc" rustc');
  expect(bootstrap).toContain('install_seed "$physical_seed"');

});

test("Linux session persistence keeps the Playwright cache inside the checkout", () => {
  const start = bootstrap.indexOf("persist_linux_session() {");
  const end = bootstrap.indexOf("\nif host_is_musl; then", start);
  expect(start).toBeGreaterThan(0);
  expect(end).toBeGreaterThan(start);
  const home = join(generated, "session-home"), repo = join(generated, "session-repo");
  mkdirSync(home, {recursive: true});
  const result = execute(bootstrap.slice(start, end) + "\npersist_linux_session\n", {HOME: home, XDG_CONFIG_HOME: join(home, "config"), REPO_ROOT: repo, CMAKE_PRESET: "", PATH: `${linuxHost("session-host")}:${process.env.PATH}`});
  expect(result.status, result.stderr).toBe(0);
  const file = readFileSync(join(home, "config", "environment.d", "semio.conf"), "utf8");
  const playwright = `${repo}/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`;
  expect(file).toContain("CMAKE_PRESET=linux-prototype");
  expect(file).toContain(`PLAYWRIGHT_BROWSERS_PATH="${playwright}"`);
  expect(file).toContain("DOTNET_CLI_TELEMETRY_OPTOUT=1");
  expect(existsSync(playwright)).toBe(true);
  expect(file.includes("/home/deck")).toBe(false);
  expect(file.replaceAll(repo, "").includes("/Users/")).toBe(false);
});

test("user-local Zig wrappers target host glibc unless a target is already set", () => {
  const home = join(generated, "zig-home"), bin = join(generated, "zig-bin"), data = join(generated, "zig 🎯' data");
  const zig = join(data, "semio", "zig", "v0.14.1", "zig"), recorded = join(generated, "zig-args");
  mkdirSync(join(data, "semio", "zig", "v0.14.1"), {recursive: true});
  writeFileSync(zig, "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$SEMIO_TEST_ZIG_ARGS\"\n", {mode: 0o755});
  const script = body("ensure_user_cc", "ensure_user_pkg_config") + `
log() { :; }
host_pin() { printf '%s\\n' '{"version":"0.14.1"}'; }
pin_field() { printf '%s\\n' 0.14.1; }
ensure_user_cc
`;
  const result = execute(script, {HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: bin, PATH: `${linuxHost("zig-host")}:${withoutCompilers("zig-tools", ["cat", "mkdir", "ln", "chmod", "rm", "mktemp", "sed", "awk", "grep", "dirname", "basename", "tr", "cp", "mv", "head", "tail", "sh", "bash", "env", "printf", "wc", "sort", "cut"])}`, SEMIO_TEST_ZIG_ARGS: recorded});
  expect(result.status, result.stderr).toBe(0);
  const machine = spawnSync("uname", ["-m"], {encoding: "utf8"}).stdout.trim();
  const triple = machine === "x86_64" || machine === "amd64" ? "x86_64-linux-gnu" : machine === "aarch64" || machine === "arm64" ? "aarch64-linux-gnu" : "";
  const wrapper = join(bin, "c++");
  expect(readFileSync(wrapper, "utf8")).toContain(triple || "exec");
  expect(readFileSync(wrapper, "utf8")).toContain("x86_64-macos");
  expect(readFileSync(wrapper, "utf8")).toContain("aarch64-macos");
  const darwinStart = bootstrap.indexOf("\n  Darwin)\n");
  const darwinEnd = bootstrap.indexOf("\n  Linux)\n", darwinStart);
  expect(darwinStart).toBeGreaterThan(0);
  expect(darwinEnd).toBeGreaterThan(darwinStart);
  const darwin = bootstrap.slice(darwinStart, darwinEnd);
  expect(darwin).toContain("ensure_user_cc");
  expect(darwin).toContain("ensure_user_pkg_config");

  expect(readlinkSync(join(bin, "zig"))).toBe(zig);
  writeFileSync(wrapper, readFileSync(wrapper, "utf8") + "\n# kept\n");
  const kept = execute(script, {HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: bin, PATH: `${bin}:/usr/bin:/bin`, LC_ALL:"C", SEMIO_TEST_ZIG_ARGS: recorded});
  expect(kept.status, kept.stderr).toBe(0);
  expect(readFileSync(wrapper, "utf8")).toContain("# kept");
  expect(readlinkSync(join(bin, "zig"))).toBe(zig);

  const plain = spawnSync(wrapper, ["-dumpmachine"], {encoding: "utf8", env: {...process.env, PATH: `${linuxHost("zig-host")}:${process.env.PATH}`, SEMIO_TEST_ZIG_ARGS: recorded}});
  expect(plain.status, plain.stderr).toBe(0);
  const plainArgs = readFileSync(recorded, "utf8").trim().split("\n");
  if (triple) expect(plainArgs.slice(0, 3)).toEqual(["c++", "-target", triple]);
  const explicit = spawnSync(wrapper, ["-target", "aarch64-linux-musl", "-dumpmachine"], {encoding: "utf8", env: {...process.env, PATH: `${linuxHost("zig-host")}:${process.env.PATH}`, SEMIO_TEST_ZIG_ARGS: recorded}});
  expect(explicit.status, explicit.stderr).toBe(0);
  expect(readFileSync(recorded, "utf8").trim().split("\n")).toEqual(["c++", "-target", "aarch64-linux-musl", "-dumpmachine"]);
});

test("stale user-local Zig wrappers gain a host glibc target and system compilers stay", () => {
  const home = join(generated, "refresh-home"), bin = join(generated, "refresh-bin"), data = join(generated, "refresh-data"), system = join(generated, "refresh-system");
  const zig = join(data, "semio", "zig", "v0.14.1", "zig");
  mkdirSync(join(data, "semio", "zig", "v0.14.1"), {recursive: true});
  mkdirSync(bin, {recursive: true});
  mkdirSync(system, {recursive: true});
  writeFileSync(zig, "#!/bin/sh\nexit 0\n", {mode: 0o755});
  for (const name of ["cc", "c++"]) writeFileSync(join(bin, name), "#!/bin/sh\nexec /old/zig " + (name === "cc" ? "cc" : "c++") + " \"$@\"\n", {mode: 0o755});
  const script = body("ensure_user_cc", "ensure_user_pkg_config") + `
log() { :; }
host_pin() { printf '%s\\n' '{"version":"0.14.1"}'; }
pin_field() { printf '%s\\n' 0.14.1; }
ensure_user_cc
`;
  const refreshed = execute(script, {HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: bin, PATH: `${bin}:/usr/bin:/bin`});
  expect(refreshed.status, refreshed.stderr).toBe(0);
  expect(readFileSync(join(bin, "c++"), "utf8")).toContain("-target");
  for (const name of ["cc", "c++"]) writeFileSync(join(bin, name), "#!/bin/sh\nexec /old/zig " + name + " -target aarch64-macos \"$@\"\n# wrong-os\n", {mode: 0o755});
  const wrongOs = execute(script, {HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: bin, PATH: `${bin}:/usr/bin:/bin`});
  expect(wrongOs.status, wrongOs.stderr).toBe(0);
  expect(readFileSync(join(bin, "c++"), "utf8")).not.toContain("# wrong-os");
  const hostTriple = spawnSync("uname", ["-m"], {encoding: "utf8"}).stdout.trim() === "aarch64" || spawnSync("uname", ["-m"], {encoding: "utf8"}).stdout.trim() === "arm64" ? "aarch64-linux-gnu" : "x86_64-linux-gnu";
  expect(readFileSync(join(bin, "c++"), "utf8")).toContain(hostTriple);
  const selected = join(generated, "selected-compiler");
  mkdirSync(selected, {recursive: true});
  const selectedDriver = '#!/bin/sh\nexec /vendor/clang -target aarch64-macos "$@"\n';
  for (const name of ["cc", "c++"]) writeFileSync(join(selected, name), selectedDriver, {mode: 0o755});
  const preserved = execute(script, {HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: selected, PATH: `${selected}:/usr/bin:/bin`});
  expect(preserved.status, preserved.stderr).toBe(0);
  for (const name of ["cc", "c++"]) expect(readFileSync(join(selected, name), "utf8")).toBe(selectedDriver);
  for (const name of ["cc", "c++"]) writeFileSync(join(system, name), "#!/bin/sh\nprintf system\\n\n", {mode: 0o755});
  const kept = execute(script, {HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: join(generated, "refresh-empty"), PATH: `${system}:/usr/bin:/bin`});
  expect(kept.status, kept.stderr).toBe(0);
  expect(readFileSync(join(system, "cc"), "utf8")).toContain("system");
  expect(existsSync(join(generated, "refresh-empty", "cc"))).toBe(false);
  const outerBin = join(generated, "outer-bin"), outerData = join(generated, "outer-data"), outerSystem = join(generated, "outer-system");
  mkdirSync(join(outerData, "semio", "zig", "v0.14.1"), {recursive: true});
  mkdirSync(outerBin, {recursive: true});
  mkdirSync(outerSystem, {recursive: true});
  writeFileSync(join(outerData, "semio", "zig", "v0.14.1", "zig"), "#!/bin/sh\nexit 0\n", {mode: 0o755});
  for (const name of ["cc", "c++"]) writeFileSync(join(outerBin, name), "#!/bin/sh\nexec /old/zig " + name + " \"$@\"\n", {mode: 0o755});
  const outer = body("ensure_user_cc", "ensure_user_pkg_config") + body("ensure_native_toolchain", "ensure_rust_toolchain") + `
log() { :; }
host_pin() { printf '%s\n' '{"version":"0.14.1"}'; }
pin_field() { printf '%s\n' 0.14.1; }
ensure_user_pkg_config() { :; }
report_missing_tools() { :; }
uname() { if [ "$1" = -s ]; then printf Linux; else command uname "$@"; fi; }
ensure_native_toolchain
`;
  const throughSetup = execute(outer, {HOME: join(generated, "outer-home"), XDG_DATA_HOME: outerData, LOCAL_BIN: outerBin, PATH: `${outerBin}:/usr/bin:/bin`});
  expect(throughSetup.status, throughSetup.stderr).toBe(0);
  expect(readFileSync(join(outerBin, "c++"), "utf8")).toContain("-target");
  for (const name of ["cc", "c++"]) writeFileSync(join(outerSystem, name), "#!/bin/sh\nprintf system\n\n", {mode: 0o755});
  const throughSystem = execute(outer, {HOME: join(generated, "outer-home"), XDG_DATA_HOME: outerData, LOCAL_BIN: join(generated, "outer-empty"), PATH: `${outerSystem}:/usr/bin:/bin`});
  expect(throughSystem.status, throughSystem.stderr).toBe(0);
  expect(existsSync(join(generated, "outer-empty", "cc"))).toBe(false);
});

test("a fresh Unix checkout synchronizes scopes before workspace setup and preserves a sync failure", () => {
  const start = bootstrap.indexOf("repo_bootstrap() {"), end = bootstrap.indexOf("\n#endregion 🔖️RepoBootstrap",start);
  expect(start).toBeGreaterThan(0);
  expect(end).toBeGreaterThan(start);
  const boot = bootstrap.slice(start,end);
  const log = join(generated,"bootstrap-order.txt");
  const harness = boot + `
BOOTSTRAP_REPO=repo
verified_repo() { printf repo; }
ensure_launcher() { :; }
log() { :; }
repo() {
  printf '%s\\n' "$*" >> "$SEMIO_TEST_REPO_LOG"
  if [ "$*" = 'dependencies sync --all' ]; then return "$SEMIO_TEST_SYNC_EXIT"; fi
}
repo_bootstrap
`;
  const commands = ["dependencies ensure","run repo-mcp:install","--help","dependencies sync --all","run workspace:setup","run @semio-tech/repo-developer-tools:setup-debugger"];
  writeFileSync(log,"");
  const installOnly = execute(harness,{LOCAL_BIN:generated,REPO_ROOT:generated,SEMIO_TEST_REPO_LOG:log,SEMIO_TEST_SYNC_EXIT:"37",SKIP_REPO_BOOTSTRAP:"0",REPO_BOOTSTRAP_INSTALL_ONLY:"1"});
  expect(installOnly.status,installOnly.stderr).toBe(0);
  expect(readFileSync(log,"utf8").trim().split("\n"),"the install-only mode of the ready stage `native` stops after the verified native command").toEqual(commands.slice(0,3));
  for (const exit of [0,37]) {
    writeFileSync(log,"");
    const result = execute(harness,{LOCAL_BIN:generated,REPO_ROOT:generated,SEMIO_TEST_REPO_LOG:log,SEMIO_TEST_SYNC_EXIT:String(exit),SKIP_REPO_BOOTSTRAP:"0"});
    expect(result.status,result.stderr).toBe(exit);
    expect(readFileSync(log,"utf8").trim().split("\n")).toEqual(exit===0?commands:commands.slice(0,4));
  }
});

test("Windows bootstrap ensures the dependencies before the first repo run and synchronizes scopes before workspace setup", () => {
  const windows = readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1"),"utf8");
  const commands = ['"run", "repo-mcp:install"','"dependencies", "sync", "--all"','"run", "workspace:setup"'].map(command=>windows.indexOf(command));
  expect(windows.indexOf('"dependencies", "ensure"')).toBeGreaterThanOrEqual(0);
  expect(windows.indexOf('"dependencies", "ensure"')).toBeLessThan(commands[0]!);
  expect(commands[0]).toBeGreaterThanOrEqual(0);
  expect(commands[1]).toBeGreaterThan(commands[0]!);
  expect(commands[2]).toBeGreaterThan(commands[1]!);
});

test("Windows debugger setup continues when install privileges are missing", () => {
  const windows = readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1"), "utf8");
  expect(windows).toContain('run", "@semio-tech/repo-developer-tools:setup-debugger"');
  expect(windows).toContain("Native debugger setup needs noninteractive install privileges or a working LLDB already on PATH. Setup continues.");
  expect(windows.indexOf("setup-debugger")).toBeGreaterThan(windows.indexOf('run", "workspace:setup"'));
});

test("Linux lightningcss follows ldd and treats a missing glibc report as glibc", async () => {
  const { linuxNativeLibcV1, linuxHostLibcV1 } = await import('../../../../📚️library/🎛️commands/🔧️setup/🟦️.ts');
  expect(linuxNativeLibcV1("ldd (Ubuntu GLIBC 2.39-0ubuntu8.4) 2.39")).toBe("gnu");
  expect(linuxNativeLibcV1("")).toBe("gnu");
  expect(linuxNativeLibcV1("musl libc (x86_64)\nVersion 1.2.5")).toBe("musl");
  expect(linuxHostLibcV1()).toBe("gnu");
});

test("pinned Node links npm when the matching node has no npm", () => {
  const version = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).engines.node as string;
  const home = join(generated, "node-home"), data = join(generated, "node-data"), bin = join(data, "semio", "node", `v${version}`, "bin"), local = join(home, ".local", "bin"), kept = join(generated, "node-kept");
  mkdirSync(bin, { recursive: true });
  mkdirSync(kept, { recursive: true });
  for (const name of ["node", "npm", "npx", "corepack"]) writeFileSync(join(bin, name), "#!/bin/sh\n", { mode: 0o755 });
  const head = body("ensure_node", "dotnet_sdk_pin") + `
log() { :; }
host_pin() { printf 'pin called\\n' >&2; return 1; }
node() { printf 'v%s\\n' "$SEMIO_NODE_VERSION"; }
`;
  const result = execute(head + "ensure_node\n", { REPO_ROOT: root, HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: local, PATH: "/usr/bin:/bin", SEMIO_NODE_VERSION: version });
  expect(result.status, result.stderr).toBe(0);
  expect(result.stderr).not.toContain("pin called");
  for (const name of ["node", "npm", "npx", "corepack"]) expect(readFileSync(join(local, name), "utf8")).toBe("#!/bin/sh\n");
  const skip = execute(head + "npm() { :; }\nensure_node\n", { REPO_ROOT: root, HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: kept, PATH: "/usr/bin:/bin", SEMIO_NODE_VERSION: version });
  expect(skip.status, skip.stderr).toBe(0);
  expect(existsSync(join(kept, "npm"))).toBe(false);
  const nodeElsewhere = join(generated, "node-elsewhere"), nodeLinked = join(generated, "node-linked");
  mkdirSync(nodeElsewhere, {recursive: true});
  for (const name of ["node", "npm", "npx", "corepack"]) writeFileSync(join(nodeElsewhere, name), "#!/bin/sh\nprintf '" + (name === "node" ? "v" + version : name) + "\\n'\n", {mode: 0o755});
  const nodeLinkedResult = execute(body("ensure_node", "dotnet_sdk_pin") + "\nlog() { :; }\nhost_pin() { printf 'pin called\\n' >&2; return 1; }\nensure_node\n", { REPO_ROOT: root, HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: nodeLinked, PATH: `${nodeElsewhere}:/usr/bin:/bin`, SEMIO_NODE_VERSION: version });
  expect(nodeLinkedResult.status, nodeLinkedResult.stderr).toBe(0);
  expect(nodeLinkedResult.stderr).not.toContain("pin called");
  for (const name of ["node", "npm", "npx", "corepack"]) expect(readlinkSync(join(nodeLinked, name))).toBe(join(nodeElsewhere, name));

});

test("pinned uv installs uvx when uv is already new enough", () => {
  const home = join(generated, "uv-home"), local = join(home, "bin"), archive = join(generated, "uv.tar.gz"), packed = join(generated, "uv-pack", "pkg");
  mkdirSync(packed, { recursive: true });
  for (const name of ["uv", "uvx"]) writeFileSync(join(packed, name), "#!/bin/sh\nprintf '" + name + "'\n", { mode: 0o755 });
  const packedTar = spawnSync("tar", ["-czf", archive, "-C", join(generated, "uv-pack"), "pkg"], { encoding: "utf8" });
  expect(packedTar.status, packedTar.stderr).toBe(0);
  const head = body("ensure_uv", "run_privileged") + `
log() { :; }
host_pin() { printf '{}'; }
pin_field() { printf '0.11.6'; }
fetch_pinned() { cp "$SEMIO_TEST_ARCHIVE" "$2"; }
`;
  const installed = execute(head + "uv() { printf 'uv 0.11.6\\n'; }\nensure_uv\n", { REPO_ROOT: root, HOME: home, LOCAL_BIN: local, TMPDIR: generated, SEMIO_TEST_ARCHIVE: archive });
  expect(installed.status, installed.stderr).toBe(0);
  for (const name of ["uv", "uvx"]) expect(readFileSync(join(local, name), "utf8")).toContain(name);
  const kept = join(generated, "uv-kept");
  mkdirSync(kept, { recursive: true });
  const skip = execute(head + "fetch_pinned() { printf 'fetched\\n' >&2; return 1; }\nuv() { printf 'uv 0.11.6\\n'; }\nuvx() { :; }\nversion_at_least() { return 0; }\nensure_uv\n", { REPO_ROOT: root, HOME: home, LOCAL_BIN: kept, TMPDIR: generated, SEMIO_TEST_ARCHIVE: archive });
  expect(skip.status, skip.stderr).toBe(0);
  expect(skip.stderr).not.toContain("fetched");
  expect(existsSync(join(kept, "uvx"))).toBe(false);
  const elsewhere = join(generated, "uv-elsewhere"), linked = join(generated, "uv-linked");
  mkdirSync(elsewhere, {recursive: true});
  for (const name of ["uv", "uvx"]) writeFileSync(join(elsewhere, name), "#!/bin/sh\nprintf '" + name + " 0.11.6\\n'\n", {mode: 0o755});
  const linkedResult = execute(head + "version_at_least() { return 0; }\nfetch_pinned() { printf 'fetched\\n' >&2; return 1; }\nensure_uv\n", { REPO_ROOT: root, HOME: home, LOCAL_BIN: linked, PATH: `${elsewhere}:/usr/bin:/bin`, TMPDIR: generated, SEMIO_TEST_ARCHIVE: archive });
  expect(linkedResult.status, linkedResult.stderr).toBe(0);
  expect(linkedResult.stderr).not.toContain("fetched");
  expect(readlinkSync(join(linked, "uv"))).toBe(join(elsewhere, "uv"));
  expect(readlinkSync(join(linked, "uvx"))).toBe(join(elsewhere, "uvx"));

});

test("an existing .NET SDK is linked into the local bin", () => {
  const sdk = JSON.parse(readFileSync(join(root, "global.json"), "utf8")).sdk.version as string;
  const source = join(generated, "dotnet-source"), local = join(generated, "dotnet-local");
  mkdirSync(source, { recursive: true });
  writeFileSync(join(source, "dotnet"), "#!/bin/sh\nif [ \"$1\" = --list-sdks ]; then printf '%s [/sdk]\\n' \"$SEMIO_DOTNET_SDK\"; fi\n", { mode: 0o755 });
  const script = body("dotnet_sdk_pin", "link_user_tool") + `
log() { :; }
pin_row() { printf 'pin called\\n' >&2; return 1; }
ensure_dotnet
`;
  const result = execute(script, { REPO_ROOT: root, HOME: join(generated, "dotnet-home"), LOCAL_BIN: local, PATH: `${source}:${process.env.PATH}`, SEMIO_DOTNET_SDK: sdk });
  expect(result.status, result.stderr).toBe(0);
  expect(result.stderr).not.toContain("pin called");
  expect(readFileSync(join(local, "dotnet"), "utf8")).toContain("--list-sdks");
});

test("a missing global.json is diagnosed as an incomplete source tree without a sed error", () => {
  const empty = join(generated, "dotnet-no-pin");
  mkdirSync(empty, { recursive: true });
  const result = execute(body("dotnet_sdk_pin", "link_user_tool") + `
log() { printf '%s\\n' "$*" >&2; }
pin_row() { printf 'pin called\\n' >&2; return 1; }
ensure_dotnet
`, { REPO_ROOT: empty, HOME: join(generated, "dotnet-no-pin-home"), LOCAL_BIN: join(generated, "dotnet-no-pin-local"), PATH: "/usr/bin:/bin" });
  expect(result.status).toBe(1);
  expect(result.stderr).toContain("global.json is missing or unreadable");
  expect(result.stderr).not.toContain("sed:");
  expect(result.stderr).not.toContain("pin called");
});

test("the .NET installer is retried with diagnostics before provisioning fails", () => {
  const directory = join(generated, "dotnet-retry");
  const local = join(directory, "local"), counter = join(directory, "count"), installer = join(directory, "dotnet-install.sh");
  mkdirSync(directory, { recursive: true });
  writeFileSync(installer, `#!/bin/bash\nn=$(($(cat "$SEMIO_TEST_COUNT" 2>/dev/null || echo 0) + 1))\nprintf '%s' "$n" > "$SEMIO_TEST_COUNT"\n[ "$n" -ge "$SEMIO_TEST_SUCCEED_AT" ] || exit 1\nmkdir -p "$DOTNET_ROOT"\nprintf '#!/bin/sh\\n' > "$DOTNET_ROOT/dotnet"\nchmod 755 "$DOTNET_ROOT/dotnet"\n`, { mode: 0o755 });
  const run = (succeedAt: string) => execute(body("dotnet_sdk_pin", "link_user_tool") + `
log() { printf '%s\\n' "$*" >&2; }
pin_row() { printf 'row'; }
fetch_pinned() { cp "$SEMIO_TEST_INSTALLER" "$2"; }
provide_curl() { return 0; }
provide_tar_gzip() { return 0; }
ensure_dotnet
`, { REPO_ROOT: root, HOME: join(directory, "home"), DOTNET_ROOT: join(directory, "root"), LOCAL_BIN: local, PATH: "/usr/bin:/bin", SEMIO_DOTNET_BACKOFF: "0", SEMIO_TEST_INSTALLER: installer, SEMIO_TEST_COUNT: counter, SEMIO_TEST_SUCCEED_AT: succeedAt });
  const recovered = run("3");
  expect(recovered.status, recovered.stderr).toBe(0);
  expect(recovered.stderr).toContain("install attempt 2 failed (arch ");
  expect(existsSync(join(local, "dotnet"))).toBe(true);
  writeFileSync(counter, "0");
  const exhausted = run("99");
  expect(exhausted.status).toBe(1);
  expect(readFileSync(counter, "utf8")).toBe("3");
});

test("Rust commands already on PATH are linked into the local bin", () => {
  const start = bootstrap.indexOf("link_user_tool() {");
  const end = bootstrap.indexOf("\nensure_launcher() {", start);
  const cargo = join(generated, "rust-cargo", "bin"), other = join(generated, "rust-other"), local = join(generated, "rust-local");
  mkdirSync(cargo, {recursive: true});
  mkdirSync(other, {recursive: true});
  for (const name of ["rustup", "cargo", "rustc"]) writeFileSync(join(other, name), "#!/bin/sh\nprintf '" + name + "'\n", {mode: 0o755});
  const result = execute(bootstrap.slice(start, end) + "\nlink_installed_rust\n", {LOCAL_BIN: local, CARGO_HOME: join(generated, "rust-cargo"), PATH: `${other}:${process.env.PATH}`});
  expect(result.status, result.stderr).toBe(0);
  for (const name of ["rustup", "cargo", "rustc"]) expect(readFileSync(join(local, name), "utf8")).toContain(name);
});

test("an incomplete pinned Node tree is replaced so npm exists", () => {
  const version = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).engines.node as string;
  const home = join(generated, "node-incomplete-home"), data = join(generated, "node-incomplete-data"), bin = join(data, "semio", "node", `v${version}`, "bin"), local = join(home, ".local", "bin");
  mkdirSync(bin, { recursive: true });
  writeFileSync(join(bin, "node"), "#!/bin/sh\nprintf node\\n", { mode: 0o755 });
  const script = body("unpack_tar_xz", "dotnet_sdk_pin") + `
log() { :; }
host_pin() { printf '{}'; }
pin_field() { printf '%s' "$SEMIO_NODE_VERSION"; }
fetch_pinned() { :; }
tar() {
  mkdir -p "$SEMIO_NODE_BIN"
  printf '#!/bin/sh\\nprintf node\\n' > "$SEMIO_NODE_BIN/node"
  printf '#!/bin/sh\\nprintf npm\\n' > "$SEMIO_NODE_BIN/npm"
  chmod 755 "$SEMIO_NODE_BIN/node" "$SEMIO_NODE_BIN/npm"
}
node() { printf 'v%s\\n' "$SEMIO_NODE_VERSION"; }
ensure_node
`;
  const result = execute(script, { REPO_ROOT: root, HOME: home, XDG_DATA_HOME: data, LOCAL_BIN: local, PATH: "/usr/bin:/bin", SEMIO_NODE_VERSION: version, SEMIO_NODE_BIN: bin });
  expect(result.status, result.stderr).toBe(0);
  expect(readFileSync(join(local, "npm"), "utf8")).toContain("npm");
});

test("Go uses the repository toolchain on all three platforms", () => {
  const setup = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/🔣️.json"), "utf8")) as {tools:{id:string;pin:{file:string;pointer:string};setup:unknown;locate:unknown}[]};
  const go = setup.tools.find((row) => row.id === "go")!;
  const toolchains = JSON.parse(readFileSync(join(root, go.pin.file), "utf8")) as {go:{tool:{version:string;release:string;distributions:{host:string;archive:string;sha256:string;binaries:string[]}[]}}};
  expect(go.setup).toEqual({kind:"native",tool:"go"});
  expect(go.locate).toEqual([{kind:"provisioned",family:"native",executable:"go",tool:"go"}]);
  expect(go.pin.pointer).toBe("/go/tool/version");
  const assetPins = bootstrapSchema.definitions.Pins.const.assets.filter(({tool}) => tool === "go");
  expect(toolchains.go.tool.distributions.length).toBe(assetPins.length);
  for (const asset of assetPins) {
    const distribution = toolchains.go.tool.distributions.find(({host}) => host === `${asset.platform}-${asset.arch}`)!;
    expect(asset.version).toBe(toolchains.go.tool.version);
    expect(asset.url).toBe(`${toolchains.go.tool.release}/${distribution.archive}`);
    expect(asset.sha256).toBe(distribution.sha256);
    expect(distribution.binaries).toEqual(asset.platform === "win32" ? ["go.exe","gofmt.exe"] : ["go","gofmt"]);
  }
});

test("an xz archive unpacks with Python when tar cannot read xz", () => {
  const directory = join(generated, "xz-python");
  const archive = join(directory, "sample.tar.xz");
  const dest = join(directory, "out");
  mkdirSync(directory, {recursive: true});
  const created = spawnSync("python3", ["-c", [
    "import io, lzma, os, tarfile",
    "archive = os.environ['A']",
    "payload = b'#!/bin/sh\\nprintf npm\\n'",
    "buffer = io.BytesIO()",
    "with tarfile.open(fileobj=buffer, mode='w') as tar:",
    "    info = tarfile.TarInfo('node-v1/bin/npm')",
    "    info.size = len(payload)",
    "    info.mode = 0o755",
    "    tar.addfile(info, io.BytesIO(payload))",
    "with lzma.open(archive, 'wb') as output:",
    "    output.write(buffer.getvalue())",
  ].join("\n")], {env: {...process.env, A: archive}});
  expect(created.status, created.stderr?.toString()).toBe(0);
  const result = execute(body("unpack_tar_xz", "ensure_node") + `
tar() { return 1; }
unpack_tar_xz "$ARCHIVE" "$DEST"
`, {ARCHIVE: archive, DEST: dest});
  expect(result.status, result.stderr).toBe(0);
  expect(readFileSync(join(dest, "bin", "npm"), "utf8")).toContain("npm");
});

test("pinned downloads use Python when curl and SHA-256 tools are missing", async () => {
  const directory = join(generated, "py-https");
  const key = join(directory, "key.pem");
  const cert = join(directory, "cert.pem");
  const dest = join(directory, "tool");
  mkdirSync(directory, {recursive: true});
  const rejected = execute(body("verify_sha256", "fetch_pinned") + `
command() { if [ "$1" = "-v" ] && [ "$2" = curl ]; then return 1; fi; builtin command "$@"; }
log() { :; }
download_verified "http://127.0.0.1/tool" abcdef "$DEST"
`, {DEST: dest});
  expect(rejected.status).not.toBe(0);
  expect(existsSync(dest)).toBe(false);
  const made = spawnSync("openssl", ["req", "-x509", "-newkey", "rsa:2048", "-keyout", key, "-out", cert, "-days", "1", "-nodes", "-subj", "/CN=127.0.0.1", "-addext", "subjectAltName=IP:127.0.0.1"], {encoding: "utf8"});
  expect(made.status, made.stderr).toBe(0);
  const server = spawn("python3", ["-c", [
    "import http.server, os, ssl",
    "class Handler(http.server.BaseHTTPRequestHandler):",
    "    def do_GET(self):",
    "        body = b'pinned-bytes'",
    "        self.send_response(200)",
    "        self.send_header('Content-Length', str(len(body)))",
    "        self.end_headers()",
    "        self.wfile.write(body)",
    "    def log_message(self, format, *args):",
    "        return",
    "server = http.server.HTTPServer(('127.0.0.1', 0), Handler)",
    "context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)",
    "context.minimum_version = ssl.TLSVersion.TLSv1_2",
    "context.load_cert_chain(os.environ['CERT'], os.environ['KEY'])",
    "server.socket = context.wrap_socket(server.socket, server_side=True)",
    "print(server.server_address[1], flush=True)",
    "server.serve_forever()",
  ].join("\n")], {env: {...process.env, CERT: cert, KEY: key}, stdio: ["ignore", "pipe", "pipe"]});
  const port = await new Promise<string>((resolvePort, rejectPort) => {
    let buffer = "";
    const fail = () => rejectPort(new Error(server.stderr?.read()?.toString() ?? "https server exited"));
    server.once("exit", fail);
    server.stdout?.on("data", (chunk) => {
      buffer += chunk.toString();
      const line = buffer.split("\n")[0]?.trim();
      if (line) {
        server.removeListener("exit", fail);
        resolvePort(line);
      }
    });
  });
  try {
    const digest = spawnSync("python3", ["-c", "import hashlib; print(hashlib.sha256(b'pinned-bytes').hexdigest())"], {encoding: "utf8"}).stdout.trim();
    const result = execute(body("verify_sha256", "fetch_pinned") + `
command() { if [ "$1" = "-v" ] && { [ "$2" = curl ] || [ "$2" = sha256sum ] || [ "$2" = shasum ]; }; then return 1; fi; builtin command "$@"; }
log() { :; }
download_verified "https://127.0.0.1:$PORT/tool" "$DIGEST" "$DEST"
`, {DEST: dest, DIGEST: digest, PORT: port, SSL_CERT_FILE: cert});
    expect(result.status, result.stderr).toBe(0);
    expect(readFileSync(dest, "utf8")).toBe("pinned-bytes");
  } finally {
    server.kill();
  }
});

test("pinned uv unpacks with Python when tar cannot read gzip", () => {
  const home = join(generated, "uv-gz-home"), local = join(home, "bin"), archive = join(generated, "uv-gz.tar.gz"), packed = join(generated, "uv-gz-pack", "pkg");
  mkdirSync(packed, {recursive: true});
  for (const name of ["uv", "uvx"]) writeFileSync(join(packed, name), "#!/bin/sh\nprintf '" + name + "'\n", {mode: 0o755});
  const packedTar = spawnSync("tar", ["-czf", archive, "-C", join(generated, "uv-gz-pack"), "pkg"], {encoding: "utf8"});
  expect(packedTar.status, packedTar.stderr).toBe(0);
  const result = execute(body("ensure_uv", "run_privileged") + `
log() { :; }
host_pin() { printf '{}'; }
pin_field() { printf '0.11.6'; }
fetch_pinned() { cp "$SEMIO_TEST_ARCHIVE" "$2"; }
tar() { return 1; }
uv() { printf 'uv 0.0.0\\n'; }
ensure_uv
`, {REPO_ROOT: root, HOME: home, LOCAL_BIN: local, TMPDIR: generated, SEMIO_TEST_ARCHIVE: archive});
  expect(result.status, result.stderr).toBe(0);
  for (const name of ["uv", "uvx"]) expect(readFileSync(join(local, name), "utf8")).toContain(name);
});

test("the .NET installer downloads through Python when curl is missing", async () => {
  const directory = join(generated, "dotnet-curl");
  const key = join(directory, "key.pem");
  const cert = join(directory, "cert.pem");
  const home = join(directory, "home");
  const local = join(directory, "local");
  const pathDir = join(directory, "path");
  const installer = join(directory, "dotnet-install.sh");
  const payload = join(home, ".dotnet", "payload");
  mkdirSync(pathDir, {recursive: true});
  for (const source of ["/usr/bin", "/bin"]) {
    for (const name of readdirSync(source)) {
      if (name === "curl" || existsSync(join(pathDir, name))) continue;
      try { symlinkSync(join(source, name), join(pathDir, name)); } catch {}
    }
  }
  writeFileSync(installer, "#!/bin/bash\nset -eu\nmkdir -p \"$DOTNET_ROOT\"\ncurl --retry 2 --retry-delay 0 --connect-timeout 15 -fsSL -o \"$DOTNET_ROOT/payload\" \"$SEMIO_TEST_URL\"\ncurl -sI \"$SEMIO_TEST_URL\" | grep -qi content-length\nprintf '#!/bin/sh\\n' > \"$DOTNET_ROOT/dotnet\"\nchmod 755 \"$DOTNET_ROOT/dotnet\"\n", {mode: 0o755});
  const made = spawnSync("openssl", ["req", "-x509", "-newkey", "rsa:2048", "-keyout", key, "-out", cert, "-days", "1", "-nodes", "-subj", "/CN=127.0.0.1", "-addext", "subjectAltName=IP:127.0.0.1"], {encoding: "utf8"});
  expect(made.status, made.stderr).toBe(0);
  const server = spawn("python3", ["-c", [
    "import http.server, os, ssl",
    "class Handler(http.server.BaseHTTPRequestHandler):",
    "    def do_GET(self):",
    "        body = b'dotnet-sdk'",
    "        self.send_response(200)",
    "        self.send_header('Content-Length', str(len(body)))",
    "        self.end_headers()",
    "        self.wfile.write(body)",
    "    def do_HEAD(self):",
    "        self.send_response(200)",
    "        self.send_header('Content-Length', '10')",
    "        self.end_headers()",
    "    def log_message(self, format, *args):",
    "        return",
    "server = http.server.HTTPServer(('127.0.0.1', 0), Handler)",
    "context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)",
    "context.minimum_version = ssl.TLSVersion.TLSv1_2",
    "context.load_cert_chain(os.environ['CERT'], os.environ['KEY'])",
    "server.socket = context.wrap_socket(server.socket, server_side=True)",
    "print(server.server_address[1], flush=True)",
    "server.serve_forever()",
  ].join("\n")], {env: {...process.env, CERT: cert, KEY: key}, stdio: ["ignore", "pipe", "pipe"]});
  const port = await new Promise<string>((resolvePort, rejectPort) => {
    let buffer = "";
    const fail = () => rejectPort(new Error(String(server.stderr?.read() ?? "https server exited")));
    server.once("exit", fail);
    server.stdout?.on("data", (chunk) => {
      buffer += chunk.toString();
      const line = buffer.split("\n")[0]?.trim();
      if (line) {
        server.removeListener("exit", fail);
        resolvePort(line);
      }
    });
  });
  try {
    const result = execute(body("dotnet_sdk_pin", "link_user_tool") + `
log() { :; }
pin_row() { printf 'row'; }
fetch_pinned() { cp "$SEMIO_TEST_INSTALLER" "$2"; }
ensure_dotnet
`, {REPO_ROOT: root, HOME: home, DOTNET_ROOT: "", LOCAL_BIN: local, PATH: pathDir, SSL_CERT_FILE: cert, SEMIO_TEST_INSTALLER: installer, SEMIO_TEST_URL: `https://127.0.0.1:${port}/sdk`});
    expect(result.status, result.stderr).toBe(0);
    expect(readFileSync(payload, "utf8")).toBe("dotnet-sdk");
    expect(existsSync(join(local, "dotnet"))).toBe(true);
  } finally {
    server.kill();
  }
});

test("an xz archive keeps relative symlinks that stay inside the destination", () => {
  const directory = join(generated, "xz-link");
  const archive = join(directory, "node.tar.xz");
  const escaped = join(directory, "escape.tar.xz");
  const dest = join(directory, "out");
  const outside = join(directory, "escape-out");
  mkdirSync(directory, {recursive: true});
  const writeArchive = (path: string, link: string) => {
    const created = spawnSync("python3", ["-c", [
      "import io, lzma, os, tarfile",
      "archive, link = os.environ['A'], os.environ['L']",
      "payload = b'npm-cli'",
      "buffer = io.BytesIO()",
      "with tarfile.open(fileobj=buffer, mode='w') as tar:",
      "    info = tarfile.TarInfo('node-v1/lib/npm-cli.js')",
      "    info.size = len(payload)",
      "    info.mode = 0o755",
      "    tar.addfile(info, io.BytesIO(payload))",
      "    linked = tarfile.TarInfo('node-v1/bin/npm')",
      "    linked.type = tarfile.SYMTYPE",
      "    linked.linkname = link",
      "    tar.addfile(linked)",
      "with lzma.open(archive, 'wb') as output:",
      "    output.write(buffer.getvalue())",
    ].join("\n")], {env: {...process.env, A: path, L: link}});
    expect(created.status, created.stderr?.toString()).toBe(0);
  };
  writeArchive(archive, "../lib/npm-cli.js");
  writeArchive(escaped, "../../outside");
  const unpack = body("unpack_tar_xz", "ensure_node") + `
tar() { return 1; }
unpack_tar_xz "$ARCHIVE" "$DEST"
`;
  const kept = execute(unpack, {ARCHIVE: archive, DEST: dest});
  expect(kept.status, kept.stderr).toBe(0);
  expect(spawnSync("readlink", [join(dest, "bin", "npm")], {encoding: "utf8"}).stdout.trim()).toBe("../lib/npm-cli.js");
  expect(readFileSync(join(dest, "lib", "npm-cli.js"), "utf8")).toBe("npm-cli");
  const rejected = execute(unpack, {ARCHIVE: escaped, DEST: outside});
  expect(rejected.status).not.toBe(0);
  expect(existsSync(join(outside, "bin", "npm"))).toBe(false);
});

test("a gzip SDK archive unpacks when tar cannot read gzip", () => {
  const directory = join(generated, "tar-gz"), bin = join(directory, "bin"), archive = join(directory, "sdk.tar.gz"), dest = join(directory, "out");
  mkdirSync(bin, {recursive: true});
  writeFileSync(join(bin, "tar"), "#!/bin/sh\nexit 1\n", {mode: 0o755});
  const created = spawnSync("python3", ["-c", [
    "import gzip, io, os, tarfile",
    "payload = b'sdk'",
    "buffer = io.BytesIO()",
    "with tarfile.open(fileobj=buffer, mode='w') as tar:",
    "    info = tarfile.TarInfo('dotnet')",
    "    info.size = len(payload)",
    "    info.mode = 0o755",
    "    tar.addfile(info, io.BytesIO(payload))",
    "with gzip.open(os.environ['A'], 'wb') as output:",
    "    output.write(buffer.getvalue())",
  ].join("\n")], {env: {...process.env, A: archive}});
  expect(created.status, created.stderr?.toString()).toBe(0);
  const result = execute(body("provide_tar_gzip", "provide_curl") + `
provide_tar_gzip
mkdir -p "$DEST"
tar -xzf "$ARCHIVE" -C "$DEST"
`, {PATH: `${bin}:${process.env.PATH}`, ARCHIVE: archive, DEST: dest});
  expect(result.status, result.stderr).toBe(0);
  expect(readFileSync(join(dest, "dotnet"), "utf8")).toBe("sdk");
});

test("owned C driver translates Rust vendors into the pinned backend target grammar without changing arguments",()=>{
 const cases:readonly {input:readonly string[];target:string;rest:readonly string[]}[]=JSON.parse(readFileSync(new URL("./compiler-targets.json",import.meta.url),"utf8"));
 expect(new Ajv().validate({type:"array",minItems:9,items:{type:"object",additionalProperties:false,required:["input","target","rest"],properties:{input:{type:"array",items:{type:"string"}},target:{type:"string",pattern:"^[a-zA-Z0-9_]+-[a-zA-Z0-9_.]+(?:-[a-zA-Z0-9_.]+)?$"},rest:{type:"array",items:{type:"string"}}}}},cases)).toBe(true);
 const compilerData=join(generated,"compiler data"),compilerBin=join(generated,"compiler bin"),backend=join(compilerData,"semio/zig/v0.14.1/zig");
 mkdirSync(join(compilerData,"semio/zig/v0.14.1"),{recursive:true});mkdirSync(compilerBin,{recursive:true});
 writeFileSync(backend,'#!/bin/sh\nprintf "%s\\n" "$@"\n',{mode:0o755});
 const quote=(value:string)=>"'"+value.replaceAll("'","'\\''")+"'";
 for(const row of cases){
  const script=body("ensure_user_cc","ensure_user_pkg_config")+'\nlog(){ :; }\nhost_pin(){ printf "{}"; }\npin_field(){ printf "0.14.1"; }\ncommand(){ if [ "$1" = "-v" ] && { [ "$2" = cc ] || [ "$2" = c++ ]; }; then return 1; fi; builtin command "$@"; }\nensure_user_cc\n"$LOCAL_BIN/cc" '+row.input.map(quote).join(" ");
  const result=execute(script,{LOCAL_BIN:compilerBin,XDG_DATA_HOME:compilerData});
  expect(result.status,result.stderr).toBe(0);expect(result.stdout.trim().split("\n"),JSON.stringify(row)).toEqual(["cc","-target",row.target,...row.rest]);
 }
 for(const name of ["cc","c++","gcc","g++"]){
  const missing=spawnSync(join(compilerBin,name),["--target"],{encoding:"utf8"});
  expect(missing.status).toBe(2);expect(missing.stderr).toContain("C compiler target requires a value");
 }
});


const attemptPolicy = bootstrapSchema.definitions.RustupInstallation.const;
const powerShell = process.platform === "win32" ? "powershell.exe" : process.env.SEMIO_TEST_POWERSHELL;
const rustupAttemptFixture = (directory: string, row: (typeof attempts.cases)[number], suffix: string) => {
  const home = join(directory, "rustup"), tools = join(home, "toolchains");
  const target = join(tools, attempts.toolchain), owner = join(home, attemptPolicy.attemptPrefix + attempts.toolchain);
  mkdirSync(tools, {recursive:true});
  if (row.target === "link") {
    const outside = join(directory, "other");
    mkdirSync(outside);
    symlinkSync(outside, target, process.platform === "win32" ? "junction" : "dir");
  } else if (row.target !== "absent") {
    mkdirSync(join(target, "bin"), {recursive:true});
    for (const program of attemptPolicy.requiredPrograms.split(" ")) {
      if (row.target === "compiler" || row.target === "unrunnable" || row.target === "incomplete" && program !== "rustdoc") writeFileSync(join(target, "bin", program + suffix), row.target === "unrunnable" && program === "rustdoc" ? "broken rustdoc" : "rustc" === program ? "previous compiler" : "previous " + program);
    }
  }
  if (row.receipt !== "none") writeFileSync(owner, row.receipt === "owned" ? `${attempts.toolchain}\n` : "foreign\n");
  const events = join(directory, "events");
  return {owner, target, events, env:{REPO_ROOT:root, RUSTUP_HOME:home, PINS_FILE:pins, SELECTED:String(row.selected), TARGET_STATE:row.target, TOOLCHAIN:attempts.toolchain, MARKER:owner, TARGET:target, EVENTS:events, INSTALL_EXIT:String(row.installExit)}};
};

for (const [index, row] of attempts.cases.entries()) {
  test.skipIf(process.platform === "win32")(`Unix Rustup recovery: ${row.name}`, () => {
    const {owner, target, events, env} = rustupAttemptFixture(join(generated, `unix-rust-attempt-${index}`), row, "");
    const program = body("pin_field", "host_pin") + body("ensure_rust_toolchain", "ensure_node") + `
log() { :; }
rustup() {
  case "$1 $2" in
    'show active-toolchain')
      if [ "$SELECTED" = false ]; then printf '%s\\n' 'different override'; return 0; fi
      if [ "$TARGET_STATE" = compiler ] || [ "$TARGET_STATE" = incomplete ] || [ "$TARGET_STATE" = unrunnable ]; then printf "%s (overridden by '%s/rust-toolchain.toml')\\n" "$TOOLCHAIN" "$REPO_ROOT"; return 0; fi
      printf "error: override toolchain '%s' is not installed: the toolchain file at '%s/rust-toolchain.toml' specifies an uninstalled toolchain\\n" "$TOOLCHAIN" "$REPO_ROOT" >&2
      return 1 ;;
    'run '*)
      [ "$(cat "$RUSTUP_HOME/toolchains/$TOOLCHAIN/bin/$3" 2>/dev/null)" != "broken rustdoc" ] ;;
    'toolchain uninstall')
      [ "$3" = "$TOOLCHAIN" ] || return 115
      echo uninstall >> "$EVENTS"
      rm -rf "$RUSTUP_HOME/toolchains/$TOOLCHAIN" ;;
    'toolchain install')
      if [ -f "$MARKER" ] && [ "$(cat "$MARKER")" = "$TOOLCHAIN" ]; then
        echo 'install owned' >> "$EVENTS"
      else
        echo 'install plain' >> "$EVENTS"
      fi
      return "$INSTALL_EXIT" ;;
    *) return 116 ;;
  esac
}
cd "$REPO_ROOT" || exit 117
install_rustup_toolchain_with_receipt
`;
    const result = execute(program, env);
    expect(result.status, result.stderr).toBe(row.installExit);
    expect(readFileSync(events, "utf8").trim().split("\n")).toEqual(row.events);
    expect(existsSync(owner)).toBe(row.retained);
    if (row.target === "compiler") expect(readFileSync(join(target,"bin","rustc"),"utf8")).toBe("previous compiler");
    const db = new Database(":memory:");
    try {
      const {retire} = db.query("select (?1 in ('partial', 'incomplete', 'unrunnable') and ?2 = 1) as retire").get(row.target, Number(row.selected)) as {retire:number};
      expect(row.events.includes("uninstall")).toBe(retire === 1);
    } finally { db.close(); }
  });

  test.skipIf(powerShell === undefined)(`PowerShell Rustup recovery: ${row.name}`, () => {
    const {owner, target, events, env} = rustupAttemptFixture(join(generated, `ps-rust-attempt-${index}`), row, ".exe");
    const source = readFileSync(join(root, attemptPolicy.windows), "utf8");
    const recovery = source.slice(source.indexOf("function Get-RustupAttemptToolchain {"), source.indexOf("function Ensure-RustToolchain {"));
    const script = `
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$script:PinsFile = $env:PINS_FILE
${recovery}
function Write-Step { }
function Get-CapturedRustup {
  if ($args[0] -ceq 'run') {
    if ((Get-Content -LiteralPath (Join-Path $env:TARGET ('bin\\' + $args[2] + '.exe')) -Raw) -ceq 'broken rustdoc') { Write-Error 'not runnable' }
    return
  }
  if (($args -join ' ') -cne 'show active-toolchain') { throw 'Changes require the owned Rustup process function' }
  if ($env:RUSTUP_AUTO_INSTALL -ne '0') { throw 'Selection must not cause installation' }
  if ($env:SELECTED -eq 'false') { return 'different override' }
  $config = Join-Path $env:REPO_ROOT 'rust-toolchain.toml'
  if ($env:TARGET_STATE -eq 'compiler' -or $env:TARGET_STATE -eq 'incomplete' -or $env:TARGET_STATE -eq 'unrunnable') { return "$env:TOOLCHAIN (overridden by '$config')" }
  return "error: override toolchain '$env:TOOLCHAIN' is not installed: the toolchain file at '$config' specifies an uninstalled toolchain"
}
function Invoke-RustupCommandUnderLock {
  param($Lock, [string]$FilePath, [string]$repoRoot, [string]$Retire)
  if ($Retire) {
    if ($Retire -cne $env:TOOLCHAIN) { throw 'Toolchain identity changed' }
    [IO.File]::AppendAllText($env:EVENTS, "uninstall" + [Environment]::NewLine)
    Remove-Item -Recurse -LiteralPath $env:TARGET
  } else {
    $owned = (Test-Path -LiteralPath $env:MARKER -PathType Leaf) -and [IO.File]::ReadAllText($env:MARKER) -ceq ($env:TOOLCHAIN + [char]10)
    $event = if ($owned) { 'install owned' } else { 'install plain' }
    [IO.File]::AppendAllText($env:EVENTS, $event + [Environment]::NewLine)
    if ([int]$env:INSTALL_EXIT) { throw 'fixture install interruption' }
  }
}
try { Invoke-PinnedRustupToolchain -FilePath 'Get-CapturedRustup' -repoRoot $env:REPO_ROOT }
catch { if ($_.Exception.Message -eq 'fixture install interruption') { exit ([int]$env:INSTALL_EXIT) }; throw }
`;
    const command = Buffer.from(script, "utf16le").toString("base64");
    const result = spawnSync(powerShell!, ["-NoProfile", "-NonInteractive", "-EncodedCommand", command], {encoding:"utf8", env:{...process.env,...env}});
    expect(result.status, result.stderr).toBe(row.installExit);
    expect(readFileSync(events, "utf8").trim().split(/\r?\n/u)).toEqual(row.events);
    expect(existsSync(owner)).toBe(row.retained);
    if (row.target === "compiler") expect(readFileSync(join(target,"bin","rustc.exe"),"utf8")).toBe("previous compiler");
  });
}
