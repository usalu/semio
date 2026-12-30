import { spawnSync } from "node:child_process";
import { installAndLaunch } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/Device.ts";

const [apk] = process.argv.slice(2);
const call = (command: string, args: readonly string[]) => {
  const result = spawnSync(command, [...args], { encoding: "utf8" });
  if (result.status !== 0) throw new Error(command + " " + args.join(" ") + ": " + result.stderr);
  return result.stdout;
};
await installAndLaunch(process.env.ANDROID_HOME!, apk!, "org.semio.fleet", "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-ANDROID-APP-FOR-THE-REPO-DASHBOARD/🗑️generated/emulator.log", {
  environment: process.env,
  run: async (command, args) => void process.stdout.write(call(command, args)),
  capture: async (command, args) => call(command, args),
  log: text => console.log(text),
}, new AbortController().signal);
