#!/usr/bin/env repo
/** 🧊️ Materializes the driver's closed workspace inside a frozen checked tree and prints the Cargo arguments that build the component there. argv: <tree>. */
import { join, resolve } from "node:path";
import { closeCargoInvocationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🔌️invocation/🟦️.ts";

const tree = resolve(process.argv[2]!);
const answer = closeCargoInvocationV1({ root: tree, cwd: tree, args: ["build", "--locked", "--manifest-path", join(tree, "🌎️hub/Cargo.toml"), "-p", "semio-hub-raster-component", "--lib", "--target", "wasm32-wasip2", "--profile", "release", "--keep-going", "--message-format=json"] });
console.log("ANSWER " + JSON.stringify(answer.kind === "closed" ? { kind: answer.kind, args: answer.args, generated: answer.generated } : answer));
