import { runUnitCacheMainV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts";
import { nxAuthorizerCapturedBase64V1, nxAuthorizerCapturedHeldV1, captureNxAuthorizerSourcesV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
if (typeof nxAuthorizerCapturedBase64V1 !== "function" || typeof nxAuthorizerCapturedHeldV1 !== "function" || typeof captureNxAuthorizerSourcesV1 !== "function") throw Error("Current authorizer exports are incomplete");
if (typeof runUnitCacheMainV1 !== "function") throw Error("Current compiler wrapper entry is incomplete");
console.log("Live authorizer exports and Rust unit wrapper load under Bun");
