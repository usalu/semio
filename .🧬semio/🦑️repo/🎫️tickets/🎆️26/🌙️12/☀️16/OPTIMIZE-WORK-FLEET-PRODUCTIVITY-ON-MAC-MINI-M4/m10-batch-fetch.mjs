import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {call} from "./mesh-call.mjs";
const root="/Users/ueli/Documents/semio",origin="g1-m10",plan=JSON.parse(readFileSync(join(import.meta.dirname,"🗑️generated","g1-m10.plan.json"),"utf8"));
const wanted=plan.local.filter(file=>file.mtimeMs>=new Date("2026-12-17T12:00:00+01:00").getTime()&&new RegExp(process.env.M10_FETCH??"X^","u").test(file.path)||file.mtimeMs>=new Date("2026-12-17T12:00:00+01:00").getTime()&&/🛍️products\/💻️os\/.*🪣️pending-raster\/|🖼️raster-finalizer\/|🧊️wgpu\/🎟️prepared\/📤️staging\/|🧊️wgpu\/⚙️engine\/🪟️surfaces\/🚚️resource\/📄️raster-sources\//u.test(file.path));
const apply=process.argv[2]==="apply",report=[];
for(let at=0;at<wanted.length;at+=20){
 const batch=wanted.slice(at,at+20),answer=await call(origin,"read",{paths:batch.map(file=>file.path)},180),result=answer.answer?.result;
 if(answer.status!==0||result===undefined)throw Error(JSON.stringify(answer).slice(0,300));
 for(const row of result.rows){
  const target=join(root,...row.path.split("/"));
  if(row.error!==undefined){report.push({path:row.path,outcome:row.error});continue;}
  const data=Buffer.from(row.base64,"base64");
  if(createHash("sha256").update(data).digest("hex")!==row.sha256||data.length!==row.bytes){report.push({path:row.path,outcome:"sha-mismatch"});continue;}
  if(existsSync(target)){report.push({path:row.path,outcome:"exists"});continue;}
  if(apply){mkdirSync(dirname(target),{recursive:true});const temp=`${target}.m10-${process.pid}`;writeFileSync(temp,data,{flag:"wx"});if(existsSync(target)){report.push({path:row.path,outcome:"exists"});continue;}renameSync(temp,target);}
  report.push({path:row.path,outcome:apply?"written":"would-write",bytes:row.bytes,sha256:row.sha256});
 }
 if(result.rest.length>0)report.push({rest:result.rest});
}
console.log(JSON.stringify({wanted:wanted.length,report},null,1));
