import {createServer} from "node:http";
import {spawn} from "node:child_process";
import {startLiveness} from "./preview-liveness.ts";

const child = spawn(process.execPath, ["-e", "setInterval(()=>{},1000)"], {stdio: "ignore"});
const server = createServer((_, response) => response.end("ok")).listen(0, "127.0.0.1", () => {
  startLiveness({url: `http://127.0.0.1:${(server.address() as {port: number}).port}/`, intervalMs: 300, probeTimeoutMs: 500, strikes: 2, staleMs: 900});
  console.log("child " + child.pid);
  if (process.argv[2] === "block") setTimeout(() => { for (;;); }, 3000);
});
