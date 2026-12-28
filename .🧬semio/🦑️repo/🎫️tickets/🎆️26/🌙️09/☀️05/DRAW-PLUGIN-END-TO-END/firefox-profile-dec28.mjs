import { firefox } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const profile = fileURLToPath(new URL("./🗑️generated/ff-launch", import.meta.url));
await mkdir(profile, { recursive: true });
await writeFile(`${profile}/user.js`, 'user_pref("browser.shell.checkDefaultBrowser", false);\n');
for (const mode of ["persistent", "explicit"]) {
  let context;
  try {
    context = await firefox.launchPersistentContext(profile, {
      timeout: 8000,
      ...(mode === "explicit" ? { env: { ...process.env, XRE_PROFILE_PATH: profile, XRE_PROFILE_LOCAL_PATH: profile } } : {}),
    });
    const page = context.pages()[0] ?? await context.newPage();
    await page.goto(process.argv[2] ?? "about:blank", { waitUntil: "domcontentloaded", timeout: 7000 });
    console.log(JSON.stringify({ mode, runtime: await page.evaluate(() => ({
      userAgent: navigator.userAgent,
      jspi: typeof WebAssembly.Suspending === "function" && typeof WebAssembly.promising === "function",
      gzip: typeof DecompressionStream === "function",
    })) }));
    break;
  } catch (error) {
    console.error(`${mode}: ${error.message.slice(0, 4200)}`);
  } finally {
    await context?.close();
  }
}
