import {writeFileSync} from "node:fs";
writeFileSync(process.argv[2]!,"started");
process.on("SIGTERM",()=>process.exit(0));
setInterval(()=>{},1000);
