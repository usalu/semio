
test("descendants use one observation even if the owner grows immediately",async()=>{
 let samples=0;
 const read=async()=>++samples===1?"1 0 4096\n2 1 1536\n3 2 1536\n4 0 2048":"1 0 16384";
 const scope={attached:[4],excluded:new Set([3])};
 const observed=await observeDescendantsMegabytesV1(1,read,"darwin",undefined,undefined,"resident",undefined,scope);
 expect(samples).toBe(1);
 expect(observed).toBe(3);
});

test("descendants exclude owner before rounding the distribution to MiB",async()=>{
 const observed=await observeDescendantsMegabytesV1(1,async()=>"1 0 1023\n2 1 1023","darwin",undefined,undefined,"resident");
 expect(observed).toBe(0);
});

test("descendants use the same membership walk on Linux and Windows",async()=>{
 const rows=[{pid:1,parent:0},{pid:2,parent:1},{pid:3,parent:2}];
 let linuxLists=0,windowsTables=0;
 const linux={list:async()=>{linuxLists++;return rows.map(row=>String(row.pid));},
  read:async(path:string)=>{const [,,id,field]=path.split("/");const row=rows.find(row=>row.pid===Number(id))!;
   return field==="status"?`PPid: ${row.parent}\nVmRSS: 5120 kB\n`:`Pss: ${row.pid*1024} kB\nSwapPss: 0 kB\n`;}};
 const ignored=async()=>{throw Error("unexpected command");};
 const windows={processes:()=>{windowsTables++;return{known:true as const,rows:rows.map(row=>({...row,privateBytes:row.pid*1024**2,workingSetBytes:null}))};}};
 expect(await observeDescendantsMegabytesV1(1,ignored,"linux",linux)).toBe(5);
 expect(linuxLists).toBe(1);
 expect(await observeDescendantsMegabytesV1(1,ignored,"win32",undefined,undefined,"footprint",windows as Parameters<typeof observeDescendantsMegabytesV1>[6])).toBe(5);
 expect(windowsTables).toBe(1);
});
