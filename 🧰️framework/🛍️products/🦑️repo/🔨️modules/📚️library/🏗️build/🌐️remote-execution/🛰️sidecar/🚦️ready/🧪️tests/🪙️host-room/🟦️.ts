import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{readyHostRoomV1}from"../../🟦️.ts";
import{HostCommitmentRoomErrorV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🌍️host-ledger/🟦️.ts";

/** 🪙️ Contract: the host commitment refusal of the real ledger (g1-m02-87: 22.8 GB free below a 24.5 GB floor) is read as a host room fault with its measured megabytes, as an independent Python reading of the same schema pattern reads it; any other line is not.
 * @see ../../🟦️.ts */
const lines=[
 "Internal error: "+new HostCommitmentRoomErrorV1({version:1,reason:"insufficient-free-after-floor",availableBytes:22788431872,floorBytes:24510719591,heldBytes:0,requestedBytes:4294967296,shortfallBytes:"2796029543"}).message+" (reference ba74d75d)",
 "Internal error: "+new HostCommitmentRoomErrorV1({version:1,reason:"held-commitments",availableBytes:32982646784,floorBytes:24510719591,heldBytes:8589934592,requestedBytes:4294967296,shortfallBytes:"4412974695"}).message,
 "Internal error: No space left (ENOSPC) in /x: the disk",
 "repository:command failed with exit code 1"
];
const python=(line:string)=>JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),line],{encoding:"utf8"}).stdout);

test("the refusal of the real ledger names reason and measured megabytes and equals the Python reading",()=>{
 expect(readyHostRoomV1([lines[0]!])).toEqual({reason:"insufficient-free-after-floor",availableMegabytes:21732,floorMegabytes:23375,heldMegabytes:0});
 expect(readyHostRoomV1(["a",lines[1]!,lines[3]!])).toEqual({reason:"held-commitments",availableMegabytes:31454,floorMegabytes:23375,heldMegabytes:8192});
 for(const line of lines)expect(readyHostRoomV1([line]),line).toEqual(python(line));
});

test("other refusals are no host room fault",()=>{
 expect(readyHostRoomV1([lines[2]!,lines[3]!])).toBeNull();expect(readyHostRoomV1([])).toBeNull();
});
