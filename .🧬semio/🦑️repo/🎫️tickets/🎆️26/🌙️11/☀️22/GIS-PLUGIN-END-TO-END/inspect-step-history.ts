import { spawnSync } from "node:child_process";
const path = "🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/Cargo.toml";
const result = spawnSync("git", ["show", `HEAD:${path}`], { encoding: "utf8" });
if (result.status !== 0) console.log("HEAD does not contain the step manifest.");
else console.log(result.stdout.split("\n").filter(line => line.includes("decoding") || line.includes("retirement")).join("\n"));
