import fs from "node:fs";
const words=[0,1065353216,2147483648,2139095040,4286578688,2143289345,4294967295];
const cases=Array.from({length:8},(_,n)=>{const bits=words.slice(0,n);const b=Buffer.alloc(bits.length*4);bits.forEach((v,i)=>b.writeUInt32LE(v,i*4));return {bits,base64:b.toString("base64")};});
fs.writeFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧵️body/word-base64.json',JSON.stringify({cases},null,2)+"\n");
