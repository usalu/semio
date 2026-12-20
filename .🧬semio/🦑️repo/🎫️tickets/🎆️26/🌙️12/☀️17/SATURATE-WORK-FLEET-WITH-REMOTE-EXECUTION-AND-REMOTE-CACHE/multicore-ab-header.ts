import {readFileSync} from "node:fs";
import {loadFleetSignerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
const roots=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as string[],target="/semio/cas/"+"ab".repeat(32);
const headers=loadFleetSignerV1(roots[0]!,"cache-read")!.sign({audience:"cache",method:"GET",target});
console.log(`-H "authorization: ${headers.authorization}" -H "x-semio-content-sha256: ${headers["x-semio-content-sha256"]}"`);
