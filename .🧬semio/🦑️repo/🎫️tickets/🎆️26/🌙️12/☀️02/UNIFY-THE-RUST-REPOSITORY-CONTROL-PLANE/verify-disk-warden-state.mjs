/** 💽 Check the actual disk Warden reader accepts the private current state. */
import {resolve} from "node:path";import {pathToFileURL} from "node:url";
const [root,warden]=process.argv.slice(2);const path=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts");
const {readDiskWatermarkStateV1}=await import(pathToFileURL(path).href);if(!readDiskWatermarkStateV1(warden))throw Error("private state not valid and fresh");console.log("valid-fresh");
