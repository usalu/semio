import { spawnSync } from "node:child_process";
import { toolchainRootsV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";
import { provisionGradle } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/Gradle.ts";
import { provisionJdk } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/Jdk.ts";

const { tools } = toolchainRootsV1("/Users/ueli/Documents/semio");
const environment = { ...process.env };
const call = (command: string, args: readonly string[], cwd: string) => {
  const result = spawnSync(command, [...args], { cwd, env: environment, encoding: "utf8" });
  if (result.status !== 0) throw new Error(command + ": " + result.stderr);
  return result.stdout;
};
const port = {
  platform: process.platform, offline: false, environment,
  fetch: (url: string, signal: AbortSignal) => fetch(url, { signal }),
  run: async (command: string, args: readonly string[], cwd: string) => void call(command, args, cwd),
  capture: async (command: string, args: readonly string[], cwd: string) => call(command, args, cwd),
  log: (text: string) => console.error(text),
};
const signal = new AbortController().signal;
environment.JAVA_HOME = await provisionJdk(tools, port, signal);
console.log("JAVA_HOME=" + environment.JAVA_HOME);
console.log("LAUNCHER=" + await provisionGradle(tools, port, signal));
