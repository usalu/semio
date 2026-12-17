import { execFileSync } from "node:child_process";
const lines = execFileSync("ps", ["-axo", "pid,ppid,rss,command"], { encoding: "utf8", maxBuffer: 8 * 1024 * 1024 }).split("\n");
console.log(lines.filter(line => /cargo-unit-hashes|rust-image-reclaim|dev:mcp:build|playground:stage:boot-components/.test(line)).join("\n"));
