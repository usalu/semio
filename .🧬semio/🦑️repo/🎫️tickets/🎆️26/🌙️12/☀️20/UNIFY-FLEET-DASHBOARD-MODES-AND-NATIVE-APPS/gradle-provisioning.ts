import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { stat } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";
import { gradleCommand, provisionGradle } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/Gradle.ts";
import distribution from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/gradle-distribution.json" with { type: "json" };

const directory = join(import.meta.dirname, "🗑️generated", "gradle-provisioning");
const signal = new AbortController().signal;
const environment = { ...process.env, SEMIO_LANGUAGE: "en" };
const execute = promisify(execFile);
let extractions = 0;
let probes = 0;
const port = {
  platform: process.platform,
  offline: false,
  environment,
  fetch: (url: string, signal: AbortSignal) => fetch(url, { signal }),
  run: async (program: string, args: readonly string[], cwd: string, signal: AbortSignal) => {
    extractions++;
    if (args[0] === "-c" && program === "python3") await execute(program, [...args], { cwd, signal });
    else if (program === "unzip") await execute(program, ["-q", ...args], { cwd, signal });
    else await execute(program, [...args], { cwd, signal });
  },
  capture: async (program: string, args: readonly string[]) => {
    probes++;
    assert.match(program, /java(?:\.exe)?$/);
    assert.deepEqual(args.slice(2), ["org.gradle.launcher.GradleMain", "--version"]);
    assert.ok(args[1]?.endsWith(distribution.launcher));
    return "Gradle " + distribution.version;
  },
  log: console.log,
};
await assert.rejects(provisionGradle(directory, {
  ...port, fetch: async () => new Response("wrong contents"),
}, signal));
assert.equal(extractions, 0);
const launcher = await provisionGradle(directory, port, signal);
assert.ok((await stat(launcher)).isFile());
const hits = [extractions, probes];
assert.ok(extractions > 0);
assert.equal(probes, 1);
assert.deepEqual(gradleCommand(launcher, ["assembleDebug"])[1], ["-cp", launcher, "org.gradle.launcher.GradleMain", "assembleDebug"]);
assert.equal(await provisionGradle(directory, { ...port, offline: true }, signal), launcher);
assert.deepEqual([extractions, probes], hits);
console.log("Pinned Gradle cold install, checksum refusal and warm offline reuse passed");
