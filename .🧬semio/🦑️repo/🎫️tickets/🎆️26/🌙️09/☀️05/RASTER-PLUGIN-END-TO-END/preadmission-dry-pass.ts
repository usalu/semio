#!/usr/bin/env repo
/** 🛂️ Runs the flag admission of the native driver over every compiler flag list of the repository Cargo configuration, before a release spends its start-up. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { admitCargoCompilerFlagsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const config = Bun.TOML.parse(readFileSync(resolve(root, ".cargo/config.toml"), "utf8")) as { build?: { rustflags?: string[] }; target?: Record<string, { rustflags?: string[] }> };
const lists: [string, string[]][] = [["build", config.build?.rustflags ?? []], ...Object.entries(config.target ?? {}).map(([target, row]): [string, string[]] => [target, row.rustflags ?? []])];
let findings = 0;
for (const [target, flags] of lists) {
  try {
    admitCargoCompilerFlagsV1(flags, "rustc", target === "build" ? undefined : target);
  } catch (error) {
    findings++;
    console.log(`FINDING ${target}: ${String((error as Error).message).split("\n")[0]}`);
  }
}
console.log(`flag lists ${lists.length}, findings ${findings}`);
