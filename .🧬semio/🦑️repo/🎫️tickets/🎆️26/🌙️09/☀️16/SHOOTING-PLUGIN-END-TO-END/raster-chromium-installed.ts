/** 🧭️ Launches the Chromium that `real-model-drawings.mjs` uses, where the headless shell of the shared launcher is not provisioned. */
import type { Browser, LaunchOptions } from "playwright";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

export async function launchChromium(options: Omit<LaunchOptions, "channel"> = {}): Promise<Browser> {
  const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
  return chromium.launch({ ...browserLaunchOptionsV1(), ...options, channel: "chromium" });
}
