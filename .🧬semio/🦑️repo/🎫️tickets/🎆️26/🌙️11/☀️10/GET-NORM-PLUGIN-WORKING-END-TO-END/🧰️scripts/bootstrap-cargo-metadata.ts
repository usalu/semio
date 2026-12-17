import { readFileSync } from "node:fs";
import { runtimeParseTomlV1 } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/📄️parse/🟦️.ts";

const fixture = new URL("./bootstrap-cargo-metadata.toml", import.meta.url);
console.log(JSON.stringify(runtimeParseTomlV1(readFileSync(fixture, "utf8"))));
