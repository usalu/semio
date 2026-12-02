import {expect,test} from "bun:test";
import {shareRemoteCacheMetaStringsV1,type RemoteCacheMetaV1} from "../🟦️.ts";

const text=(index:number)=>JSON.stringify({version:1,slot:index.toString(16).padStart(64,"0"),storedAt:1_800_000_000_000+index,refs:[(index*7).toString(16).padStart(64,"0")],declaration:{version:2,kind:"rust-unit",self:index.toString(16).padStart(64,"1"),toolchain:"e".repeat(64),sources:Array.from({length:24},(_,row)=>({path:`✏️s/🔌️plugins/📦️packages/${row}/🦀️.rs`.repeat(3),sha256:(row%8).toString(16).padStart(64,"a")})),externs:[]}});
const heap=async():Promise<number>=>{const specifier="bun:jsc",jsc=await import(specifier) as {heapStats():{heapSize:number}};Bun.gc(true);return jsc.heapStats().heapSize;};

test("a shared sidecar equals the sidecar it was made from, sharing it again changes nothing, and one without a declaration is returned as it is",()=>{
 const meta=JSON.parse(text(1)) as RemoteCacheMetaV1,shared=shareRemoteCacheMetaStringsV1(meta);
 expect(shared).toEqual(meta);
 expect(shareRemoteCacheMetaStringsV1(shared)).toBe(shared);
 const bare:RemoteCacheMetaV1={version:1,slot:"a".repeat(64),storedAt:1,refs:[]};
 expect(shareRemoteCacheMetaStringsV1(bare)).toBe(bare);
});

test("three thousand parsed sidecars that name the same sources take well under two thirds of the heap once their texts are shared",async()=>{
 const count=3000;
 const before=await heap();let plain:RemoteCacheMetaV1[]=Array.from({length:count},(_,index)=>JSON.parse(text(index)) as RemoteCacheMetaV1);
 const plainBytes=(await heap())-before;expect(plain.length).toBe(count);plain=[];
 const base=await heap();let sharedList:RemoteCacheMetaV1[]=Array.from({length:count},(_,index)=>shareRemoteCacheMetaStringsV1(JSON.parse(text(index)) as RemoteCacheMetaV1));
 const sharedBytes=(await heap())-base;expect(sharedList.length).toBe(count);sharedList=[];
 expect(sharedBytes).toBeLessThan(plainBytes*0.67);
});

test("sources with the same path and hash are one object across sidecars, and the strings survive more sidecars than one generation holds",()=>{
 const row={path:"p/🦀️.rs",sha256:"a".repeat(64)},make=(index:number):RemoteCacheMetaV1=>({version:1,slot:index.toString(16).padStart(64,"0"),storedAt:index,refs:[],declaration:{version:2,kind:"rust-unit",toolchain:"e".repeat(64),sources:[{...row}],externs:[]}});
 const first=shareRemoteCacheMetaStringsV1(make(1)),second=shareRemoteCacheMetaStringsV1(make(2));
 expect(first.declaration!.sources[0]).toBe(second.declaration!.sources[0]);
 expect(first.declaration!.toolchain).toBe(second.declaration!.toolchain);
 for(let index=3;index<600_000;index++)shareRemoteCacheMetaStringsV1({version:1,slot:index.toString(16).padStart(64,"0"),storedAt:index,refs:[index.toString(16).padStart(64,"2")]});
 const later=shareRemoteCacheMetaStringsV1(make(600_001));
 expect(later.declaration!.sources[0]).toEqual(row);
 expect(later.declaration!.toolchain).toBe("e".repeat(64));
});
