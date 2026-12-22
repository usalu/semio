import { dirname, join, resolve } from "node:path";

const [ownerId, log, playwright, browsers] = process.argv.slice(2);
const owner = Number(ownerId);
if (!Number.isSafeInteger(owner) || owner <= 1 || !log || !playwright || !browsers) throw Error("The live Flow activation and browser paths are required");

function activationLives(): boolean {
  const result = Bun.spawnSync(["ps", "-p", String(owner), "-o", "command="], { stderr: "ignore" });
  return result.exitCode === 0 && result.stdout.toString().includes("dev playground flow react prototype");
}

for (;;) {
  const file = Bun.file(log);
  const output = await file.exists() ? await file.text() : "";
  const origin = output.match(/^\[dev\] serving flow for agent [^\r\n]+ at (http:\/\/(?:127\.0\.0\.1|localhost):\d+)\s*$/m)?.[1];
  if (!activationLives()) throw Error("The selected Flow activation has ended");
  if (origin) {
    const smoke = join(dirname(import.meta.path), "direct-flow-smoke.ts");
    console.log(`Starting Flow browser smoke at ${origin}`);
    const run = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", smoke, origin, resolve(playwright)], {
      env: { ...process.env, PLAYWRIGHT_BROWSERS_PATH: resolve(browsers) },
      stdin: "ignore",
      stdout: "inherit",
      stderr: "inherit",
    });
    process.exit(await run.exited);
  }
  await Bun.sleep(15_000);
}
