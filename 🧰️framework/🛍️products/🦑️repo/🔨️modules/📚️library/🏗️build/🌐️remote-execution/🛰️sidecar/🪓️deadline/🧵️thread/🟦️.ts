import {parentPort,workerData} from "node:worker_threads";

/** 🧵️ The thread of the shutdown deadline: it owns no work and sleeps until the main thread tells it how long the process may still live; then it ends the process with SIGKILL, however the main thread is held (a stop that waits on a flush, a long synchronous stretch, a heap that swap has made unusable).
 * @see ../🟦️.ts */
const {pid}=workerData as {pid:number};
parentPort!.on("message",(milliseconds:number)=>{setTimeout(()=>{try{process.kill(pid,"SIGKILL");}catch{}},milliseconds);});
