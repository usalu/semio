import { firefox } from "playwright";
import { mkdir, mkdtemp, realpath, rm, stat } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, { recursive: true });
const disposable = await mkdtemp(join(generated, "ff-"));
try {
  const profile = await realpath(disposable);
  const local = join(profile, "local");
  const applicationData = join(profile, "app-data");
  await Promise.all([mkdir(local), mkdir(applicationData)]);
  await mkdir(join(applicationData, "Downloads"));
  const directory = async (path: string) => (await stat(path).catch(() => undefined))?.isDirectory() ?? false;
  console.log("Firefox profile environment", JSON.stringify({
    binaryDirectory: await directory(dirname(firefox.executablePath())),
    homeDirectory: await directory(homedir()),
    homeEnvMatches: process.env.HOME !== undefined && resolve(process.env.HOME) === resolve(homedir()),
    applicationSupport: await directory(join(homedir(), "Library", "Application Support")),
    explicitProfile: await directory(profile),
    xreProfileInherited: process.env.XRE_PROFILE_PATH !== undefined,
    xreLocalProfileInherited: process.env.XRE_PROFILE_LOCAL_PATH !== undefined,
  }));
  const cases = [
    { id: "real-path", env: process.env },
    { id: "explicit-xre", env: { ...process.env, XRE_PROFILE_PATH: profile, XRE_PROFILE_LOCAL_PATH: local } },
    ...process.platform === "darwin" ? [{ id: "isolated-app-data", env: { ...process.env, CFFIXED_USER_HOME: applicationData } }] : [],
  ];
  let navigated = false;
  for (const row of cases) {
    const context = await firefox.launchPersistentContext(profile, { headless: true, env: row.env, timeout: 12_000 }).catch((error: unknown) => {
      const message = error instanceof Error ? error.message : String(error);
      console.log(row.id, JSON.stringify({ outcome: "rejected", profileError: message.includes("Could not find profile folder."), details: message.split("\n").filter(line => /\[(?:err|out)\]/u.test(line)).slice(0, 3) }));
      return undefined;
    });
    if (context) {
      try {
        const tab = context.pages()[0] ?? await context.newPage();
        await tab.goto("data:text/html,<title>profile test</title>");
        if (await tab.title() !== "profile test") throw Error("Firefox did not navigate after launch.");
        console.log(row.id, JSON.stringify({ outcome: "navigated" }));
        navigated = true;
        break;
      } finally { await context.close(); }
    }
  }
  if (!navigated) process.exitCode = 1;
} finally { await rm(disposable, { recursive: true, force: true }); }
