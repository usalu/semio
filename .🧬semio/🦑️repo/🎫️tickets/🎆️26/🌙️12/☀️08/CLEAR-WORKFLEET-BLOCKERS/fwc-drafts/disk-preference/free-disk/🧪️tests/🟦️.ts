/** 💽️ Contract: the free disk of every worker is read from the `partitions.json` it published in the fleet store, in megabytes; a reading that is missing, malformed or older than the staleness bound is unknown (never zero), so a stale record never makes a worker look roomy.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readFleetFreeDiskV1} from "../🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("free disk is read in megabytes from fresh partition records and unknown otherwise",()=>{
 const store=mkdtempSync(join(tmpdir(),"free-disk-"));roots.push(store);
 const put=(origin:string,body:unknown)=>{const folder=join(store,"v1","origins",origin);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"partitions.json"),typeof body==="string"?body:JSON.stringify(body));};
 const now=1_000_000_000;
 put("g1-m04",{version:1,atMs:now-60_000,partitions:[],volume:{freeBytes:148*1024**3,totalBytes:500*1024**3}});
 put("g1-m05",{version:1,atMs:now-60_000,partitions:[],volume:{freeBytes:20*1024**3,totalBytes:256*1024**3}});
 put("g1-m06",{version:1,atMs:now-30*86_400_000,partitions:[],volume:{freeBytes:900*1024**3,totalBytes:926*1024**3}});
 put("g1-m07","not json");
 expect(readFleetFreeDiskV1(store,now)).toEqual(new Map([["g1-m04",148*1024],["g1-m05",20*1024]]));
 expect(readFleetFreeDiskV1(join(store,"missing"),now)).toEqual(new Map());
});
