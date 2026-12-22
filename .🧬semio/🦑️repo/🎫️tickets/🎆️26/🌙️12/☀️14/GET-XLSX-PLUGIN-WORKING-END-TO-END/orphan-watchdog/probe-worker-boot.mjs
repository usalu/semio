import { spawn } from "node:child_process";
const child = spawn(process.execPath, [process.argv[2], "{}"], { stdio: ["ignore", "inherit", "inherit", "ipc"] });
child.on("message", message => console.log(JSON.stringify(message).slice(0, 200)));
child.on("exit", code => console.log("exit " + code));
setTimeout(() => child.kill("SIGKILL"), 20000).unref();
