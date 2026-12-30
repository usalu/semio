/** 🧰️ Reads phase landmarks from the active descriptor host's Cargo diagnostic log. */
import {createReadStream} from "node:fs";
import {createInterface} from "node:readline";

const path = process.argv[2];
if (!path) throw Error("Expected a Cargo diagnostic log from the active release attempt");
let starts = 0;
const recent: string[] = [], terminal: string[] = [];
const rememberTerminal = (diagnostic: string) => {
  terminal.push(diagnostic.slice(0, 240));
  if (terminal.length > 4) terminal.shift();
};
for await (const line of createInterface({input: createReadStream(path), crlfDelay: Infinity})) {
  const packageName = /^ +Compiling ([^ ]+)/u.exec(line)?.[1];
  if (packageName) {
    starts++;
    recent.push(packageName);
    if (recent.length > 4) recent.shift();
  }
  if (/^error(\[|:)|terminated.*capacity|^ +Finished .*profile/u.test(line)) {
    rememberTerminal(line);
  } else if (line.startsWith("{") && line.includes('"reason":"compiler-message"')) {
    try {
      const {message} = JSON.parse(line);
      if (message?.level === "error" && typeof message.message === "string") {
        rememberTerminal(`${message.code?.code ?? "rustc"}: ${message.message}`);
      }
    } catch (error) {
      if (!(error instanceof SyntaxError)) throw error;
    }
  }
}
console.log(JSON.stringify({starts, recent, terminal}));
