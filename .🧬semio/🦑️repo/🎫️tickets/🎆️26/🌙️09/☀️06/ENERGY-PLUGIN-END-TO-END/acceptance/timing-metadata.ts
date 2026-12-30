/** 🧾️ Makes one bounded execution-context record for an acceptance report. */
import {randomUUID} from "node:crypto";

export type TimingMetadataInput = {
  platform: string;
  architecture: string;
  hardwareConcurrency: number | null;
  deviceMemoryGiB: number | null;
  engine: "chromium" | "firefox" | "webkit";
  browserVersion: string;
  scope: "full" | "focused";
};

export function newTimingMetadata(input: TimingMetadataInput) {
  if (input.hardwareConcurrency !== null && (!Number.isSafeInteger(input.hardwareConcurrency) || input.hardwareConcurrency < 1)) throw Error("Invalid reported browser concurrency");
  if (input.deviceMemoryGiB !== null && (!Number.isFinite(input.deviceMemoryGiB) || input.deviceMemoryGiB <= 0)) throw Error("Invalid reported browser memory");
  if (!/^[0-9]+(\.[0-9]+){0,3}$/u.test(input.browserVersion)) throw Error("Invalid browser version");
  if (!["chromium", "firefox", "webkit"].includes(input.engine) || !["full", "focused"].includes(input.scope)) throw Error("Invalid browser sample context");
  return {
    version: 1,
    runId: randomUUID(),
    startedAt: new Date().toISOString(),
    scope: input.scope,
    clock: "performance.now",
    platform: ["darwin", "linux", "win32"].includes(input.platform) ? input.platform : "other",
    architecture: ["x64", "arm64"].includes(input.architecture) ? input.architecture : "other",
    hardwareConcurrency: input.hardwareConcurrency,
    deviceMemoryGiB: input.deviceMemoryGiB,
    browser: {engine: input.engine, version: input.browserVersion},
  };
}
