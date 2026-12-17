/** 🌱️ Contract: the declared envelope of a directory partition is raised to what the largest settled crate set needs only under the exclusive image lease, only while the host keeps its floor, once (a repeat adds nothing) and without touching stored bytes; a held image and a plain host directory change nothing.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeDirectoryAnchorBytesV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../../../../../🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {growDirectoryEnvelopeV1,type DirectoryEnvelopePortsV1} from "../🟦️.ts";

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const MiB=1048576,GIB=1024**3,OLD=64*MiB;
const born=(settled:boolean=true):string=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"ee-")));roots.push(root);
 const directory=join(root,"d"),cache=join(directory,"m","u");mkdirSync(join(directory,"v"),{recursive:true});mkdirSync(cache,{recursive:true});
 if(settled)writeFileSync(join(cache,UNIT_CACHE_POLICY_V1.layout.settled),JSON.stringify({"w/c":100*MiB}));writeFileSync(join(directory,"m","blob.bin"),"stored");
 const row=statSync(join(directory,"v"),{bigint:true}),underlying={dev:String(row.dev),ino:String(row.ino),mode:Number(row.mode)};
 writeFileSync(join(directory,"fixed.dir"),nativeDirectoryAnchorBytesV1({filesystemBytes:OLD-MiB,maximumPhysicalBytes:OLD,underlying}));
 const anchor=statSync(join(directory,"fixed.dir"));
 writeFileSync(join(directory,"image.json"),JSON.stringify({version:1,mountDirectory:underlying,platform:"linux",dev:anchor.dev,ino:anchor.ino,size:anchor.size,filesystemBytes:OLD-MiB,maximumPhysicalBytes:OLD})+"\n");
 return directory;
};
const capacity=(directory:string):number=>(JSON.parse(readFileSync(join(directory,"fixed.dir"),"utf8")) as {maximumPhysicalBytes:number}).maximumPhysicalBytes;
const ports=(hostFree:number|undefined,held:boolean,log:string[],more:Partial<DirectoryEnvelopePortsV1>={})=>({lease:async()=>held?undefined:{release:()=>{log.push("release");}},hostFreeBytes:()=>hostFree,hostTotalBytes:()=>1024*GIB,evict:async()=>0,accepts:()=>true,report:(line:string)=>{log.push(line);},...more}) as DirectoryEnvelopePortsV1;

test("the envelope grows once under the lease by the missing aligned bytes, reports in the language, keeps the content and a repeat changes nothing",async()=>{
 if(process.platform==="win32"||process.platform==="darwin")return;
 const directory=born(),log:string[]=[];
 expect(await growDirectoryEnvelopeV1({directory,language:"en",ports:ports(100*GIB,false,log)})).toBe("grown");
 const grown=capacity(directory);expect(grown).toBeGreaterThan(OLD);expect((grown-OLD)%GIB).toBe(0);expect(log.at(-1)).toBe("release");expect(log.join("\n")).toContain("declared capacity was raised");
 expect(readFileSync(join(directory,"m","blob.bin"),"utf8")).toBe("stored");
 expect(await growDirectoryEnvelopeV1({directory,language:"en",ports:ports(100*GIB,false,log)})).toBe("skipped");expect(capacity(directory)).toBe(grown);
 const german=born(),lines:string[]=[];
 expect(await growDirectoryEnvelopeV1({directory:german,language:"de",ports:ports(100*GIB,false,lines)})).toBe("grown");expect(lines.join("\n")).toContain("deklarierte Kapazität");
});

test("a held image, a host below its floor, an unknown host and a plain host directory change nothing",async()=>{
 if(process.platform==="win32"||process.platform==="darwin")return;
 const directory=born(),log:string[]=[];
 expect(await growDirectoryEnvelopeV1({directory,language:"en",ports:ports(100*GIB,true,log)})).toBe("held");
 expect(await growDirectoryEnvelopeV1({directory,language:"en",ports:ports(21*GIB,false,log)})).toBe("skipped");
 expect(await growDirectoryEnvelopeV1({directory,language:"en",ports:ports(undefined,false,log)})).toBe("skipped");
 expect(capacity(directory)).toBe(OLD);expect(log).toEqual([]);
 const host=mkdtempSync(join(tmpdir(),"ee-host-"));roots.push(host);
 expect(await growDirectoryEnvelopeV1({directory:host,language:"en",ports:ports(100*GIB,false,log)})).toBe("skipped");
});

test("a fill that reached the high mark of the envelope is evicted down by the least recently used units before anything is raised, and an envelope with nothing missing stays",async()=>{
 if(process.platform==="win32"||process.platform==="darwin")return;
 const directory=born(false),log:string[]=[],blob=join(directory,"m","fill.bin");writeFileSync(blob,Buffer.alloc(60*MiB,1));
 const asked:number[]=[];
 expect(await growDirectoryEnvelopeV1({directory,language:"en",ports:ports(100*GIB,false,log,{evict:async need=>{asked.push(need);rmSync(blob);return need;}})})).toBe("evicted");
 expect(asked.length).toBe(1);expect(asked[0]).toBeGreaterThan(10*MiB);expect(asked[0]).toBeLessThan(20*MiB);
 expect(log.join("\n")).toContain("evicted toward 70 percent");expect(capacity(directory)).toBe(OLD);
 const quiet=born(false);writeFileSync(join(quiet,"m","small.bin"),Buffer.alloc(8*MiB,1));
 expect(await growDirectoryEnvelopeV1({directory:quiet,language:"en",ports:ports(100*GIB,false,[],{evict:async()=>{throw Error("evicted below the mark");}})})).toBe("skipped");
 const german=born(false),lines:string[]=[];writeFileSync(join(german,"m","fill.bin"),Buffer.alloc(60*MiB,1));
 expect(await growDirectoryEnvelopeV1({directory:german,language:"de",ports:ports(100*GIB,false,lines,{evict:async need=>need})})).toBe("evicted");expect(lines.join("\n")).toContain("verdrängt");
});

test("the declared capacity never passes its share of the host volume and never to a capacity the budget refuses, and says why",async()=>{
 if(process.platform==="win32"||process.platform==="darwin")return;
 const capped=born(),log:string[]=[];
 expect(await growDirectoryEnvelopeV1({directory:capped,language:"en",ports:ports(100*GIB,false,log,{hostTotalBytes:()=>3*GIB})})).toBe("skipped");
 expect(capacity(capped)).toBe(OLD);expect(log.join("\n")).toContain("capped at");
 const refused=born(),other:string[]=[];
 expect(await growDirectoryEnvelopeV1({directory:refused,language:"en",ports:ports(100*GIB,false,other,{accepts:()=>false})})).toBe("skipped");
 expect(capacity(refused)).toBe(OLD);expect(other).toEqual([]);
 const share=born();
 expect(await growDirectoryEnvelopeV1({directory:share,language:"en",ports:ports(100*GIB,false,[],{hostTotalBytes:()=>10*GIB})})).toBe("grown");
 expect(capacity(share)).toBeLessThanOrEqual(Math.floor(10*GIB*UNIT_CACHE_POLICY_V1.growth.envelopeHostShareBasisPoints/10000));
});
