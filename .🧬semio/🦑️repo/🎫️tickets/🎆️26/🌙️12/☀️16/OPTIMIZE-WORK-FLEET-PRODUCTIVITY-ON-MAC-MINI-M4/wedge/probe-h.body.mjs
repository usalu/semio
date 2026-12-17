const s=readFileSync(join(entry,"shim.txt"),"utf8").replace(/[^\x20-\x7e\n]/g,"").replace(/\/Users\/ueli\//g,"~/").replace(/Library\/Caches\/semio\/runtimes\/bun\/[0-9a-f]+/,"BUN");
const ps=sh("ps",["-axo","pid=,ppid=,etime=,comm="]).split("\n").filter(x=>/TCC|tccd|UserNotification|CoreServicesUIAgent/.test(x)).map(x=>x.trim().slice(0,70));
return {s:s.slice(0,150),ps};
