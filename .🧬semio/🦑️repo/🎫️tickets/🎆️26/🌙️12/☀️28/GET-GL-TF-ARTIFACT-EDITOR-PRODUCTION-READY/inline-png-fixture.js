import fs from "node:fs";
const mix=(s,w)=>{s=BigInt.asUintN(64,(s^w)*0x9e3779b97f4a7c15n);return BigInt.asUintN(64,(s<<29n)|(s>>35n));};
function key(bytes){let s=mix(0n,BigInt(bytes.length));let i=0;for(;i+8<=bytes.length;i+=8)s=mix(s,bytes.readBigUInt64LE(i));for(;i<bytes.length;i++)s=mix(s,BigInt(bytes[i]));return s.toString(16).padStart(16,"0");}
const cases=[8,24,25,26,27,32,33,1025].map(n=>{const b=Buffer.alloc(n);Buffer.from([137,80,78,71,13,10,26,10]).copy(b);if(n>=24){b.writeUInt32BE(321,16);b.writeUInt32BE(123,20);}for(let i=24;i<n;i++)b[i]=(i*37)&255;return {uri:"data:image/png;base64,"+b.toString("base64"),length:n,size:n>=24?[321,123]:null,key:key(b)};});
fs.writeFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/inline-png.json',JSON.stringify({cases,fallback:["data:image/png,%89PNG","data:image/jpeg;base64,/9j/","data:image/png;base64,iVBORw0KGgo=\n","data:image/png;base64,iVBORw0KGgp="]},null,2)+"\n");
