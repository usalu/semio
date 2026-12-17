import{parseWardenProcessTableV1,unadmittedWardenRootsV1}from"/home/deck/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
const text=await Bun.file(process.argv[2]!).text(),rows=parseWardenProcessTableV1(text),by=new Map(rows.map(r=>[r.pid,r]));
console.log("rows",rows.length,"has bun",by.has(2557818),"has python",by.has(2567466),"has cargo",by.has(2567518),"cargo parent",by.get(2567518)?.parent);
const s={id:"p",pid:2567518,parent:by.get(2567518)?.parent,kind:"cargo",rank:1,elapsedSeconds:1,megabytes:1,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,admission:512} as never;
for(const g of[[2557818],[]])console.log("grants",JSON.stringify(g),"roots",unadmittedWardenRootsV1(rows,[s],g.map(pid=>({pid}))).length);
