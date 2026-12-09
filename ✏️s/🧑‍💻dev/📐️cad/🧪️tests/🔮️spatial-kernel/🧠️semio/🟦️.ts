/// <reference types="vitest/importMeta" />
import { SemioBrepKernel } from "@semio-tech/s-spatial-kernel-ts/semio";
import {openOwnedSpatialSessionV1} from "./📦️publication/🟦️.ts";
// #region 🧪️Tests
if (import.meta.vitest) {
  const { registerTests1 } = await import("./🧪️tests/🧪️semio-tech-cad-js-spatial-kernel-semio/🟦️.ts");
  await registerTests1(import.meta.vitest, { SemioBrepKernel,openSession:openOwnedSpatialSessionV1 }, { url: import.meta.url });
}
// #endregion 🧪️Tests
