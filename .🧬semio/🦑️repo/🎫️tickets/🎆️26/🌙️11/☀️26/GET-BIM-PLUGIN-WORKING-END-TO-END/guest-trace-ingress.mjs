import {join} from "node:path";
import {pathToFileURL} from "node:url";
globalThis.self={};
await import(pathToFileURL(join(process.argv[2],"🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/👷️worker/🟦️.ts")).href);
if(typeof self.onmessage!=="function")throw Error("worker missing");
