/** 🕹️ One browser on the BIM editor that stays open and runs posted steps. usage from the repository root: `repo tools exec --light bun -- session.ts <socket> <screenshot directory> [url] [language]`, then
 * `curl --unix-socket <socket> --data-binary @step.js http://x/`; the step is an async function body over `page, driver, shot, profile, log, errors, consoleLines`. */
import { mkdir, unlink } from "node:fs/promises";
import { join } from "node:path";
import { trace } from "./trace.ts";
import { createDriver, launchEditorPage, type Language } from "../bim-editor-driver.ts";

const [socket, out, url = "http://127.0.0.1:6320", language = "en"] = process.argv.slice(2) as [string, string, string?, Language?];
await mkdir(out, { recursive: true });
await unlink(socket).catch(() => undefined);
const { browser, page, errors } = await launchEditorPage(language);
const consoleLines: string[] = [];
page.on("console", (line: any) => { if (/warn|error/u.test(line.type())) consoleLines.push(`${line.type()} ${line.text().slice(0, 500)}`); });
page.setDefaultTimeout(5000);
const driver = createDriver(page, url, out, language);
let queue: Promise<unknown> = Promise.resolve();
const run = async (body: string): Promise<string> => {
  const lines: string[] = [];
  const log = (...parts: unknown[]) => { lines.push(parts.map((part) => (typeof part === "string" ? part : JSON.stringify(part))).join(" ")); };
  const shot = async (name: string) => { await page.screenshot({ path: join(out, `${name}.png`) }); log(`shot ${join(out, `${name}.png`)}`); };
  const profile = async (name: string, act: () => Promise<void>) => { const text = await trace(browser, join(out, `${name}.trace.json`), act); await Bun.write(join(out, `${name}.profile.txt`), text); log(`profile ${join(out, `${name}.profile.txt`)}`); };
  const heard = [errors.length, consoleLines.length];
  try {
    const step = new Function("page", "driver", "shot", "profile", "log", "errors", "consoleLines", `return (async () => {${body}\n})()`);
    const value = await step(page, driver, shot, profile, log, errors, consoleLines);
    if (value !== undefined) log("=>", value);
  } catch (error) { log("THREW", error instanceof Error ? error.message.slice(0, 600) : String(error)); }
  for (const text of errors.slice(heard[0])) log("pageerror", text.slice(0, 400));
  for (const text of [...new Set(consoleLines.slice(heard[1]))].slice(0, 12)) log("console", text);
  return `${lines.join("\n")}\n`;
};
const server = Bun.serve({ unix: socket, idleTimeout: 0, fetch: async (request) => { const body = await request.text(); const answer = queue.then(() => run(body)); queue = answer; return new Response(await answer); } });
const close = async () => { server.stop(true); await browser.close(); process.exit(0); };
process.on("SIGTERM", close);
process.on("SIGINT", close);
console.log("ready", socket);
