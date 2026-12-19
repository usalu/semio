const fs=require("fs");
const root=JSON.parse(fs.readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧬️schema/🔣️.json","utf8"));
const isSlug=t=>/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(t);
const fail=[];
function ptr(r,ref){let o=r;for(const p of ref.replace(/^#/,"").split("/").slice(1))o=o?.[p.replace(/~1/g,"/").replace(/~0/g,"~")];return o}
function m(schema,value,path){
 if(schema.$ref){const t=ptr(root,schema.$ref); if(!t){fail.push(path+" bad ref "+schema.$ref);return false} return m(t,value,path)}
 if(schema.oneOf){const inner=[];const c=schema.oneOf.filter(s=>{const n=fail.length;const r=m(s,value,path);inner.push(fail.slice(n).join(","));fail.length=n;return r}).length; if(c!==1){fail.push(path+" oneOf count "+c+" :: "+inner.join(" || "));return false}}
 const obj=value&&typeof value==="object"&&!Array.isArray(value);
 if(obj&&schema.required&&schema.required.some(k=>!(k in value))){fail.push(path+" required");return false}
 if("const" in schema&&JSON.stringify(schema.const)!==JSON.stringify(value)){fail.push(path+" const");return false}
 if(schema.enum&&!schema.enum.some(e=>JSON.stringify(e)===JSON.stringify(value))){fail.push(path+" enum "+JSON.stringify(value));return false}
 switch(schema.type){
 case "object":{ if(!obj){fail.push(path+" not object");return false}
  const ks=Object.keys(value); if(schema.minProperties!=null&&ks.length<schema.minProperties||schema.maxProperties!=null&&ks.length>schema.maxProperties){fail.push(path+" propcount "+ks.length);return false}
  for(const k of ks){ if(schema.propertyNames&&!m(schema.propertyNames,k,path+"/"+k+"(name)"))return false;
   if(schema.properties&&k in schema.properties){ if(!m(schema.properties[k],value[k],path+"/"+k))return false}
   else if(schema.additionalProperties===false){fail.push(path+"/"+k+" additional");return false}
   else if(schema.additionalProperties&&typeof schema.additionalProperties==="object"){ if(!m(schema.additionalProperties,value[k],path+"/"+k))return false}}
  return true}
 case "array":{ if(!Array.isArray(value)){fail.push(path+" not array");return false}
  if(schema.minItems!=null&&value.length<schema.minItems||schema.maxItems!=null&&value.length>schema.maxItems){fail.push(path+" itemcount "+value.length);return false}
  return value.every((v,i)=>!schema.items||m(schema.items,v,path+"/"+i))}
 case "string":{ if(typeof value!=="string"){fail.push(path+" not string");return false}
  const len=[...value].length; if(schema.minLength!=null&&len<schema.minLength||schema.maxLength!=null&&len>schema.maxLength){fail.push(path+" strlen "+len+" max "+schema.maxLength);return false}
  if(schema.pattern){ const p=schema.pattern; if(p==="^[a-z0-9]+(?:-[a-z0-9]+)*$"){ if(!isSlug(value)){fail.push(path+" slug "+value);return false}} else if(p==="^[0-9a-f]{32}$"){ if(!/^[0-9a-f]{32}$/.test(value)){fail.push(path+" id");return false}} else if(p==="^[0-9a-f]{8}$"){} else {fail.push(path+" unknown pattern "+p+" value "+value);return false}}
  return true}
 case "number":case "integer":{ if(typeof value!=="number"||!isFinite(value)){fail.push(path+" not number "+value);return false}
  if(schema.type==="integer"&&!Number.isInteger(value)){fail.push(path+" not integer "+value);return false}
  if(schema.minimum!=null&&value<schema.minimum||schema.maximum!=null&&value>schema.maximum||schema.exclusiveMinimum!=null&&!(value>schema.exclusiveMinimum)){fail.push(path+" range "+value);return false}
  return true}
 case "boolean": if(typeof value!=="boolean"){fail.push(path+" not bool");return false} return true;
 case undefined: return true;
 default: fail.push(path+" type "+schema.type); return false}}
const seen=new Set();
for(const f of fs.readdirSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/🗑️generated/chaos/trail9")) for(const l of fs.readFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/🗑️generated/chaos/trail9/"+f,"utf8").split("\n")){ if(!l)continue; const r=JSON.parse(l); if(r.ev!=="refused"||!r.text.includes("value-invalid"))continue; const s=JSON.parse(r.sent).state; fail.length=0; const ok=m(root["$defs"].PresencePresentation,s.view,"/view"); const k=fail.join(" | ").slice(0,300); if(!seen.has(k)){seen.add(k);console.log(ok,k, s.place.quiz)}}
