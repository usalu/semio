/** 👟️ Returns the host blocks a mounted build image no longer uses, through the repo's own in-place kick; the image stays in use. Usage: bun return-image-space.ts <image folder> */
import { execFile } from "node:child_process";
import { join, resolve } from "node:path";

const folder = resolve(process.argv[2] ?? "");
const root = process.cwd();
const { createNativeImageKickPortV1, kickNativeImageV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts"));
const run = (program: string, args: readonly string[], signal?: AbortSignal) =>
  new Promise<string>((done, fail) => execFile(program, [...args], { signal, maxBuffer: 1 << 26 }, (error, stdout, stderr) => (error ? fail(new Error(`${program} ${args.join(" ")}: ${stderr || error.message}`)) : done(stdout))));
const port = createNativeImageKickPortV1(process.platform, { image: join(folder, "fixed.dmg"), mountPoint: join(folder, "m"), run });
if (port === null) throw new Error("This platform has no in-place return");
const outcome = await kickNativeImageV1(port, { check: () => {} });
console.log(JSON.stringify(outcome));
