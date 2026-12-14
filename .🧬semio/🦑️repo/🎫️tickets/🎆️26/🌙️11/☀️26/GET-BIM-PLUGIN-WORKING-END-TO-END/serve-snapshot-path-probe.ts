import fs from 'node:fs';const f="/Volumes/semio-store/v1/snapshots/g1-m06/1797046781608-000000-g1-server.json",target="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🟦️.ts";const files=[f,'/Volumes/semio-store/v1/snapshots/g1-server/1797043018788-000000-g1-server.json'];const rows=/(?:^|[,\{])("(?:[^"\\]|\\.)*"):(\{"hlc":"[0-9]+-[0-9]+-[^"]+","operation":"(?:put|delete|link)"(?:,"(?:[^"\\]|\\.)*"(?::(?:"(?:[^"\\]|\\.)*"|[0-9]+|true|false)))*\})/g;
for(const file of files){const fd=fs.openSync(file,'r');try{const start=fs.fstatSync(fd),read=(at,len)=>{const b=Buffer.alloc(len);return b.subarray(0,fs.readSync(fd,b,0,len,at)).toString('latin1');};
const header=JSON.parse(read(0,256).split(',"manifest":{')[0]+'}');
const decode=s=>JSON.parse(Buffer.from(s,'latin1').toString('utf8'));
const records=(at,len)=>[...read(at,len).matchAll(rows)].map(m=>({offset:at+m.index,key:decode(m[1]),entry:decode(m[2])}));
let low=0,high=start.size,visits=0;
while(high-low>32768){const middle=Math.floor((high+low)/2);const a=records(middle,32768);if(a.length===0||a.some((r,i)=>i>0&&r.key<=a[i-1].key))throw Error('Snapshot not canonical near inspected offset');const row=a[0];visits++;if(row.key<target)low=row.offset+1;else high=row.offset;}
const offset=Math.max(0,low-16384),range=records(offset,Math.min(start.size-offset,high-offset+32768));
if(range.some((r,i)=>i>0&&r.key<=range[i-1].key))throw Error('Snapshot not canonical around target');
const lower=range.findLast(r=>r.key<target),after=range.find(r=>r.key>=target);if(!lower||!after)throw Error('Lack of manifest neighbors');const end=fs.fstatSync(fd);if(end.size!==start.size||end.mtimeMs!==start.mtimeMs)throw Error('Snapshot content changed during seek');
const prefix=target.split("/").slice(0,-2).join("/")+"/";
const cluster=range.filter(row=>row.key.startsWith(prefix)).map(({key,entry})=>({key,entry}));
if(!range.some(r=>r.key>prefix+"\uffff"))throw Error("Serve folder exceeds probe window");
console.log(JSON.stringify({snapshot:header.hlc,visits,found:after.key===target?after.entry:null,lower:lower.key,after:after.key,cluster}));
}finally{fs.closeSync(fd);}}