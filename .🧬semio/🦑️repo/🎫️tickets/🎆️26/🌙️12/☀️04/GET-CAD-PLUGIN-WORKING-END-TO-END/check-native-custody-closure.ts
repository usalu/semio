import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2] ?? ".");
const nativeStorage = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage";
const build = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const entries = [
  ["fixed custody", join(nativeStorage, "🧱️fixed", "🟦️.ts")],
  ["cleanup command", join(nativeStorage, "🧹️cleanup", "🎛️command", "🟦️.ts")],
  ["repo build", join(build, "📜️script.ts")],
];
for (const [owner, path] of entries) {
  try {
    const module = await import(pathToFileURL(join(root, path)).href);
    if (owner === "fixed custody" && typeof module.withFixedFundedMountedParentV1 !== "function") {
      throw Error("The requested mounted-parent issuer is absent");
    }
    console.log(JSON.stringify({ owner, loaded: true }));
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    console.log(JSON.stringify({ owner, loaded: false, message: message.slice(0, 620) }));
    process.exitCode = 1;
  }
}
