const base=process.argv[2]??"http://127.0.0.1:17094",seconds=Number(process.argv[3]??10),concurrency=Number(process.argv[4]??64);
let n=0,ok=0;const end=Date.now()+seconds*1000;
await Promise.all(Array.from({length:concurrency},async()=>{while(Date.now()<end){const key=("0".repeat(63)+(n++).toString(16)).slice(-64);const r=await fetch(base+"/main/cas/"+key,{method:"HEAD",headers:{authorization:"Bearer t"}});await r.arrayBuffer();if(r.status===404)ok++;}}));
console.log("rps",Math.round(n/seconds),"404s",ok);
