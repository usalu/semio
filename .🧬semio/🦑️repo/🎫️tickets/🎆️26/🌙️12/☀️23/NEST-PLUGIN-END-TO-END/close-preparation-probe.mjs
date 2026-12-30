import { resolve } from "node:path";
import { closePreparationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🛠️preparation/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const answer = closePreparationV1({ root, manifest: "🌎️hub/Cargo.toml", packages: ["semio-hub-nest-component"], directory: resolve(import.meta.dirname, "🗑️generated/closed"), environment: { ...process.env, CARGO_NET_OFFLINE: "true" } });
console.log(JSON.stringify(answer));
