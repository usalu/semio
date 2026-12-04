import {test, expect} from "bun:test";
import {spawn, spawnSync} from "node:child_process";
import rows from "./windows-process-start.json";
import {readWindowsProcessStartNativeV1, type WindowsProcessBindingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts";
import {readProcessStartV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";

test("kernel identity closes each handle and never requests snapshots or command lines", () => {
 for(const row of rows){let closes=0,releases=0;const binding={open:()=>row.mode==="denied"?0n:10n,creation:(_handle:bigint,out:Buffer,exit:Buffer)=>{if(row.mode==="exception")throw Error("denied");if(row.mode==="unreadable")return 0;out.writeBigUInt64LE(133801632001230000n);if(row.mode==="exited")exit.writeBigUInt64LE(1n);return 1;},close:()=>{closes++;return 1;},release:()=>{releases++;},snapshot:()=>{throw Error("snapshot");},commandLine:()=>{throw Error("command");}} as unknown as WindowsProcessBindingV1;
  expect(readWindowsProcessStartNativeV1(7,{platform:"win32",architecture:"x64",ffi:()=>true,open:()=>binding})??null,row.name).toBe(row.expected);
  expect(closes,row.name).toBe(row.closes);expect(releases,row.name).toBe(1);
 }
});

test.if(process.platform==="win32")("fresh child creation matches independent CIM", async () => {
 const child=spawn(process.execPath,["-e","setTimeout(()=>{},30000)"],{windowsHide:true,stdio:"ignore"});
 try{
  await new Promise<void>((resolve,reject)=>{child.once("spawn",resolve);child.once("error",reject);});
  const pid=child.pid!;
  const native=readWindowsProcessStartNativeV1(pid);
  const cim=spawnSync("powershell.exe",["-NoProfile","-NonInteractive","-Command",`$p = Get-CimInstance Win32_Process -Filter 'ProcessId=${pid}'; ([DateTimeOffset]$p.CreationDate).ToUnixTimeMilliseconds()`],{encoding:"utf8",windowsHide:true,timeout:20000});
  expect(cim.status).toBe(0);expect(native).toBe(Number(cim.stdout.trim()));expect(readProcessStartV1(pid)).toBe(native);
 }finally{child.kill();}
});
