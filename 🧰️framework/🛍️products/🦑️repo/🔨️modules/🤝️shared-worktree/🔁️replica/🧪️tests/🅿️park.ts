/** 🅿️ Contract: parking an origin is one operation that writes `origins/<origin>/parked.json` and, because the daemon reads that record as a sync switch, pauses its follow and publish; unparking is the lift gate (`mayReturnToActiveV1`) and then resumes. There is no parked origin that still reads.
 * @see ../🅿️park/🟦️.ts
 * @see ./🧫️fixtures/📶️roster.json */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {parkV1,readParkV1,unparkV1} from "../🅿️park/🟦️.ts";
import {parseReplicaArgumentsV1} from "../⌨️command/🟦️.ts";
import {rosterStateOfV1} from "../📶️protocol/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const store=(origins:Readonly<Record<string,number|null>>):string=>{
 const root=mkdtempSync(join(tmpdir(),"park-"));scratch.push(root);
 for(const [origin,protocol] of Object.entries(origins)){const directory=join(root,"v1","origins",origin);mkdirSync(directory,{recursive:true});if(protocol!==null)writeFileSync(join(directory,"protocol.json"),JSON.stringify({version:1,protocol}));}
 return root;
};

test("parking writes the record once and the roster state becomes parked",async()=>{
 const root=store({"g1-m02":2});
 expect(await rosterStateOfV1(root,"g1-m02")).toBe("active");
 expect(await parkV1(root,"g1-m02","g1-server","old code",1_000)).toBe("parked");
 expect(await parkV1(root,"g1-m02","g1-server","again",2_000)).toBe("already");
 expect(await rosterStateOfV1(root,"g1-m02")).toBe("parked");
 expect(await readParkV1(root,"g1-m02")).toMatchObject({version:1,originId:"g1-m02",by:"g1-server",reason:"old code",wallMs:1_000});
});

test("unparking is refused below protocol 4 and the record stays, it resumes at protocol 4",async()=>{
 const root=store({"g1-m02":3,"g1-m03":4,"g1-m04":null});
 for(const origin of ["g1-m02","g1-m03","g1-m04"])await parkV1(root,origin,"g1-server","",1);
 expect(await unparkV1(root,"g1-m02")).toEqual({resumed:false,reason:"protocol",protocol:3});
 expect(await unparkV1(root,"g1-m04")).toEqual({resumed:false,reason:"protocol",protocol:null});
 expect(await rosterStateOfV1(root,"g1-m02")).toBe("parked");
 expect(await unparkV1(root,"g1-m03")).toEqual({resumed:true});
 expect(await rosterStateOfV1(root,"g1-m03")).toBe("active");
 expect(existsSync(join(root,"v1","origins","g1-m03","parked.json"))).toBe(false);
 expect(await unparkV1(root,"g1-m03")).toEqual({resumed:false,reason:"not-parked",protocol:4});
});

test("the verbs park and unpark take an origin and park takes a reason",()=>{
 expect(parseReplicaArgumentsV1(["park","g1-m02","--reason","old code"])).toMatchObject({operation:"park",target:"g1-m02",values:{"--reason":"old code"}});
 expect(parseReplicaArgumentsV1(["unpark","g1-m02"])).toMatchObject({operation:"unpark",target:"g1-m02"});
 expect(()=>parseReplicaArgumentsV1(["unpark","g1-m02","--reason","x"])).toThrow();
});
