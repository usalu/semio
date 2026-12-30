import { mkdir } from "node:fs/promises";
import { join } from "node:path";

/** 🦊 Gives managed Firefox test runs private app data on macOS. */
export async function firefoxAppDataV1(scratch) {
  if (process.platform !== "darwin") return {};
  const data = join(scratch, "firefox-data"), cache = join(scratch, "firefox-cache");
  await Promise.all([mkdir(data), mkdir(cache)]);
  return { env: { ...process.env, MOZ_APP_DATA: data, MOZ_LOCAL_APP_DATA: cache } };
}
