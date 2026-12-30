const fs = require("node:fs");
const { fromByteArray, toByteArray } = require("base64-js");
const rows=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
for(const r of rows){
 const b=Buffer.from(r.bytes);
 const starts=(s)=>b.subarray(0,s.length).equals(Buffer.from(s));
 const mime=starts([137,80,78,71,13,10,26,10])?"image/png":starts([255,216,255])?"image/jpeg":b.length>12&&starts("RIFF")&&b.subarray(8,12).toString()==="WEBP"?"image/webp":starts([171,75,84,88,32,50,48,187,13,10,26,10])?"image/ktx2":r.declared??"application/octet-stream";
 const encoded=fromByteArray(b);const expected=`data:${mime};base64,${encoded}`;
 if(expected!==r.expected||!Buffer.from(toByteArray(encoded)).equals(b))throw Error(r.name);
}
console.log(`base64-js and signature oracle: ${rows.length} image cases passed`);
