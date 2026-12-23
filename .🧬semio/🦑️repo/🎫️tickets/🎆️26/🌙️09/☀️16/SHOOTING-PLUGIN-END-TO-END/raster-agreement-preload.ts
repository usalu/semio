/** 🔌️ Runs a browser test on the installed Chrome when the Playwright Chromium is not provisioned. */
import { mock } from "bun:test";
import { join } from "node:path";
import * as shim from "./raster-chromium-installed.ts";

const root = join(import.meta.dir, "../../../../../../..");
mock.module(join(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts"), () => shim);
