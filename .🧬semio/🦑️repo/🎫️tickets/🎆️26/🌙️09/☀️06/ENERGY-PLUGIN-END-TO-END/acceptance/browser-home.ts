import {mkdirSync, mkdtempSync, rmSync} from "node:fs";
import {join} from "node:path";

/** 🦊️ Isolates managed Firefox's app data on macOS. @see https://bugzilla.mozilla.org/show_bug.cgi?id=2069536 */
export function browserHome(browser: string, generated: string) {
  if (process.platform !== "darwin" || browser !== "firefox") return undefined;
  mkdirSync(generated, {recursive: true});
  const root = mkdtempSync(join(generated, "ff-"));
  const close = () => rmSync(root, {recursive: true, force: true});
  try {
    mkdirSync(join(root, "Library", "Application Support"), {recursive: true, mode: 0o700});
    mkdirSync(join(root, "Downloads"), {mode: 0o700});
  } catch (error) {
    close();
    throw error;
  }
  return {env: {...process.env, CFFIXED_USER_HOME: root}, close};
}
