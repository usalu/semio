const Ajv=require("/Users/ueli/Documents/semio/node_modules/ajv");
const fs=require("fs"),glob=fs.readdirSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/🗑️generated/chaos/trail9");
const schema=JSON.parse(fs.readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧬️schema/🔣️.json","utf8"));
const ajv=new Ajv({strict:false,allErrors:true,validateSchema:false});
ajv.addSchema(schema,"root");
const v=ajv.compile({$ref:"root#/$defs/PresencePresentation"});
let n=0;
for(const f of glob) for(const l of fs.readFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/🗑️generated/chaos/trail9/"+f,"utf8").split("\n")){ if(!l) continue; const r=JSON.parse(l); if(r.ev!=="refused") continue; const s=JSON.parse(r.sent).state; if(!s.view) continue; if(!v(s.view)){ n++; const k=r.text+" | "+[...new Set(v.errors.map(e=>e.instancePath.replace(/[0-9]+/g,"N")+" "+e.message))].slice(0,4).join(" ; "); (globalThis.K=globalThis.K||{})[k]=(globalThis.K[k]||0)+1; } }
console.log("invalid",n); console.log(globalThis.K);
