import { detachStrandedNativeImageV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/🟦️.ts";
import { createNativeImageExecRunnerV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts";
import { existsSync } from "node:fs";
import { resolve } from "node:path";

const run = createNativeImageExecRunnerV1({ timeout: 120_000, maxBuffer: 16 * 1024 * 1024 });
for (const image of process.argv.slice(2).map(path => resolve(path))) {
  if (existsSync(image)) throw new Error("Refused: only the attachment of a retired (deleted) image is released: " + image);
  console.log(image.split("/").slice(-2)[0], "released", await detachStrandedNativeImageV1(run, image));
}
