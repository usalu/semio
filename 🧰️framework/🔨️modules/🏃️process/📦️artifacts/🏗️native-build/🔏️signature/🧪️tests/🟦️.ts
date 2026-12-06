import {test,expect} from "bun:test";
import {mkdtempSync,rmSync,openSync,writeSync,closeSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {open} from "node:fs/promises";
import {createHash} from "node:crypto";
import {machOSignatureDefectV1,durableArtifactDefectV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const thin=(row:(typeof fixture.cases)[number])=>{
 const commands=Buffer.alloc(row.commandBytes),header=Buffer.alloc(32),body=Buffer.alloc(row.fileBytes);
 header.writeUInt32LE(0xfeedfacf,0);header.writeUInt32LE(row.cpu,4);header.writeUInt32LE(row.commandCount,16);header.writeUInt32LE(commands.length,20);
 if(row.signature){commands.writeUInt32LE(0x1d,0);commands.writeUInt32LE(16,4);commands.writeUInt32LE(row.signature.offset,8);commands.writeUInt32LE(row.signature.span,12);}
 header.copy(body,0);commands.copy(body,32);
 if(row.signature?.magic!==undefined){body.writeUInt32BE(row.signature.magic,row.signature.offset);body.writeUInt32BE(row.signature.length,row.signature.offset+4);}
 return body;
};

test("synthetic Mach-O images are judged by the signature blob alone",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"sig-"));
 try{for(const row of fixture.cases){const path=join(directory,row.name);writeFileSync(path,row.text!==undefined?row.text:thin(row));expect({name:row.name,defect:await machOSignatureDefectV1(path)}).toEqual({name:row.name,defect:row.defect===null?undefined:expect.stringContaining(row.defect)});}}
 finally{rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin")("our verdict equals Apple's codesign on a real signed binary, intact and with a zeroed signature",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"sig-")),path=join(directory,"true");
 try{
  spawnSync("lipo",["/usr/bin/true","-thin",process.arch==="arm64"?"arm64e":"x86_64","-output",path]);spawnSync("codesign",["--force","--sign","-",path]);
  expect(spawnSync("codesign",["--verify",path]).status).toBe(0);expect(await machOSignatureDefectV1(path)).toBeUndefined();
  const otool=spawnSync("otool",["-l",path],{encoding:"utf8"}).stdout.split("\n"),at=otool.findIndex(line=>line.includes("LC_CODE_SIGNATURE")),offset=Number(otool[at+2].trim().split(/\s+/)[1]),span=Number(otool[at+3].trim().split(/\s+/)[1]);
  const handle=openSync(path,"r+");writeSync(handle,Buffer.alloc(Math.min(span,4096)),0,Math.min(span,4096),offset);closeSync(handle);
  expect(spawnSync("codesign",["--verify",path]).status).not.toBe(0);expect(await machOSignatureDefectV1(path)).toContain("not a signature");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a short or hole-ridden write fails the durable read-back, an intact one passes",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"sig-")),path=join(directory,"file"),bytes=Buffer.alloc(200000,7),expected={byteLength:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")};
 const check=async(content:Buffer)=>{writeFileSync(path,content);const file=await open(path,"r+");try{return await durableArtifactDefectV1(file,expected);}finally{await file.close();}};
 try{
  expect(await check(bytes)).toBeUndefined();
  expect(await check(bytes.subarray(0,150000))).toContain("extent");
  const holed=Buffer.from(bytes);holed.fill(0,1000,70000);expect(await check(holed)).toContain("digest");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
