import{spawn}from"node:child_process";
const[role,owner,kind]=process.argv.slice(2),self=process.argv[1];
const child=(name,ownerName,kindName,options)=>spawn(process.execPath,[self,name,ownerName,kindName],{stdio:"ignore",...options});
if(role==="run"){
 const tool=child("idle",owner,"tool",{}),service=child("idle",owner,"service",{detached:true});
 service.unref();
 process.stdout.write(JSON.stringify({tool:tool.pid,service:service.pid})+"\n");
}
setInterval(()=>{},1000);
