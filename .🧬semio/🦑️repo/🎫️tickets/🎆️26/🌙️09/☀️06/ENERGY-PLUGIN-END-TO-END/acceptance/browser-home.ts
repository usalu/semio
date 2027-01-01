import {mkdirSync, mkdtempSync, rmSync} from "node:fs";
import {join} from "node:path";
import {rm} from "node:fs/promises";
import {setTimeout as delay} from "node:timers/promises";

const PROFILE_RETRIES = 8;
const PROFILE_RETRY_DELAY_MS = 125;

/** 🧹️ Retires an isolated browser home after delayed renderer writes settle. */
export async function retireBrowserHome(remove: () => Promise<void>): Promise<void> {
  for (let attempt = 0; ; attempt++) {
    try {
      await remove();
      return;
    } catch (error) {
      const code = (error as NodeJS.ErrnoException).code;
      if (attempt === PROFILE_RETRIES || (code !== "ENOTEMPTY" && code !== "EBUSY" && code !== "EPERM")) throw error;
      await delay(PROFILE_RETRY_DELAY_MS);
    }
  }
}


/** 🦊️ Isolates managed Firefox's app data on macOS. @see https://bugzilla.mozilla.org/show_bug.cgi?id=2069536 */
export function browserHome(browser: string, generated: string) {
  if (process.platform !== "darwin" || browser !== "firefox") return undefined;
  mkdirSync(generated, {recursive: true});
  const root = mkdtempSync(join(generated, "ff-"));
  const close = () => retireBrowserHome(() => rm(root, {recursive: true, force: true}));
  try {
    mkdirSync(join(root, "Library", "Application Support"), {recursive: true, mode: 0o700});
    for (const folder of ["Documents", "Downloads"]) mkdirSync(join(root, folder), {mode: 0o700});
  } catch (error) {
    rmSync(root, {recursive: true, force: true});
    throw error;
  }
  return {env: {...process.env, CFFIXED_USER_HOME: root}, close};
}
