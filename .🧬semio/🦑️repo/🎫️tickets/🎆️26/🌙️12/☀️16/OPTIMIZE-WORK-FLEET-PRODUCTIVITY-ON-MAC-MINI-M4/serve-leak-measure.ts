import {readWorkerStatusV1,workerStatusMeshDirectoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🟨️status.mjs";
const mb=()=>{const m=process.memoryUsage();return `rss ${(m.rss/1048576).toFixed(0)} heap ${(m.heapUsed/1048576).toFixed(0)} ext ${(m.external/1048576).toFixed(0)} ab ${(m.arrayBuffers/1048576).toFixed(0)}`;};
const meshDirectory=workerStatusMeshDirectoryV1(),worktree=process.cwd(),n=Number(process.argv[2]??300);
console.log("start",mb());
for(let i=1;i<=n;i++){readWorkerStatusV1({worktree,meshDirectory});if(i%500===0)console.log(i,mb());}
Bun.gc(true);console.log("after gc",mb());
