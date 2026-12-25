/** 🪟️ One browser page as the suite's `Context`, for the tests that need their own profile and server. */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {verdict, type Context} from "./lib.ts";

export const repo = resolve(import.meta.dirname, "../../../../../../../..");
export const {chromium} = await loadPlaywrightV1(repo);
export const args = ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...process.platform === "darwin" ? ["--use-angle=metal"] : []];

export function siteContext(page: any, url: string, out: string, scenario: string, failed: {count: number}): Context & {refused: string[]} {
  mkdirSync(out, {recursive: true});
  const errors: string[] = [], refused: string[] = [];
  page.on("console", (message: any) => {if (message.type() === "error") errors.push(message.text().slice(0, 600));});
  page.on("pageerror", (error: Error) => errors.push("pageerror " + String(error).slice(0, 600)));
  page.on("response", (reply: any) => {if (reply.status() >= 400) refused.push(`${reply.status()} ${decodeURI(new URL(reply.url()).pathname)}`);});
  const record = (id: string, ok: unknown, detail = "") => {
    console.log(`${verdict({scenario, id, ok: Boolean(ok), detail}).toUpperCase()} ${scenario} ${id} ${detail}`.trim());
    if (!ok) failed.count++;
    return Boolean(ok);
  };
  return {page, url, out, errors, refused, downloads: [], check: record, pending: record,
    measure: (name, value, unit = "ms") => console.log(`[measure] ${name} ${value.toFixed(0)} ${unit}`),
    shot: async name => {await page.screenshot({path: join(out, `${scenario}-${name}.png`)}).catch(() => {});}};
}
