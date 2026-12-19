/** 🎚️ Playwright configuration of the end-to-end gate. The gate boots the stack and passes its site origin as
 * `PLAYWRIGHT_BASE_URL`; Playwright starts no server. The projects fall into the shards of the shard table and the gate
 * runs one shard per Playwright process (a wave), so no project here depends on a project of another shard:
 * - `boot` loads the site once, so a cold dev server has transformed and optimized everything before a wave starts; the gate
 *   runs it right after a stack is up;
 * - the `shared` shard (`desktop`, `phone`, `layout` and `pets`) shares one proctor on several workers: every learner is
 *   a fresh device with a handle of its own, multi-user tests open simultaneous learner contexts, and the companions are
 *   decoration whose waits count the pets' own time;
 * - the `exclusive` shard runs on one worker with a proctor of its own: `presence`, then `shortage`, then `away`, then
 *   `faults` count who is online, take the proctor away for a moment, take it away before a learner ever arrives, and let it
 *   die again and again or speak another contract; `chaos` and `reconnect` then put a whole class through failures and kill the
 *   proctor in every phase of its learners' reconnects.
 *
 * The workers of a wave come from the gate (the worker policy of the admitted memory and cores); `--workers` explicitly
 * overrides the shared shard's. Every step waits at most twenty seconds for what it expects, so a hang fails at once; the
 * limit of a whole test is ten minutes, bounding the longest journeys through every screen in both languages.
 * @see ../🔒️sessions/🔣️.json — the shard table
 * @see ../🟦️.ts — the gate that boots the stacks and runs this configuration
 * @see ../../🧪️tests — the specs
 * https://playwright.dev/docs/test-projects#dependencies */
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "@playwright/test";

const site = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const baseURL = process.env.PLAYWRIGHT_BASE_URL;
if (!baseURL) throw new Error("Run the end-to-end gate through `repo run @teaching/architecture-course:test-e2e`; it boots the stack these specs need");

/** 🖥️ The desktop window every spec but the phone's opens. */
export const DESKTOP_VIEWPORT = { width: 1440, height: 900 } as const;

/** 📱️ The phone the phone spec holds. */
export const PHONE_VIEWPORT = { width: 375, height: 812 } as const;

export default defineConfig({
  testDir: resolve(site, "🧪️tests"),
  fullyParallel: false,
  forbidOnly: true,
  retries: 0,
  workers: 1,
  timeout: 600_000,
  expect: { timeout: 20_000 },
  reporter: [["list"]],
  use: { baseURL, viewport: DESKTOP_VIEWPORT, trace: "retain-on-failure", screenshot: "only-on-failure", actionTimeout: 20_000, navigationTimeout: 60_000 },
  projects: [
    { name: "boot", testMatch: ["🚀️site-boot/🟦️.ts"] },
    { name: "desktop", fullyParallel: true, testMatch: ["🪪️first-visit/🟦️.ts", "🥞️layered-home/🟦️.ts", "🎯️quiz-runs/🟦️.ts", "⛰️challenge-levels/🟦️.ts", "🏆️live-leaderboard/🟦️.ts", "🗣️both-languages/🟦️.ts"] },
    { name: "phone", fullyParallel: true, testMatch: ["📱️phone/🟦️.ts"], use: { viewport: PHONE_VIEWPORT, isMobile: true, hasTouch: true } },
    { name: "layout", fullyParallel: true, testMatch: ["📐️adaptive-layout/🟦️.ts"] },
    { name: "presence", testMatch: ["👥️shared-presence/🟦️.ts", "📲️cross-device-presence/🟦️.ts"] },
    { name: "shortage", dependencies: ["presence"], testMatch: ["🔌️connection-shortage/🟦️.ts"] },
    { name: "away", dependencies: ["shortage"], testMatch: ["📴️proctor-away/🟦️.ts"] },
    { name: "faults", dependencies: ["away"], testMatch: ["🛟️proctor-faults/🟦️.ts"] },
    { name: "chaos", dependencies: ["faults"], timeout: 4 * 60 * 60_000, expect: { timeout: 150_000 }, use: { actionTimeout: 120_000, navigationTimeout: 150_000, trace: "off" }, testMatch: ["🌪️chaos-crowd/🟦️.ts"] },
    { name: "reconnect", dependencies: ["chaos"], timeout: 3 * 60 * 60_000, expect: { timeout: 30_000 }, use: { actionTimeout: 60_000, trace: "off" }, testMatch: ["🔁️reconnect-storm/🟦️.ts"] },
    { name: "pets", fullyParallel: true, testMatch: ["🐕️pet-walk/🟦️.ts", "🐕️pet-walk/🧭️cast-and-choices/🟦️.ts", "🐕️pet-walk/📱️phone-pets/🟦️.ts"] },
  ],
});
