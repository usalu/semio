import { plugin } from "bun";
plugin({ name: "vitest-shim", setup(build) { build.module("vitest", () => ({ exports: { describe: (_n: string, f: () => void) => f(), it: (n: string, f: () => void) => { f(); console.log("ok", n); } }, loader: "object" })); } });
const m = await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️window-scope/🟦️.ts");
m.testWindowScope();
console.log("window-scope law OK");
