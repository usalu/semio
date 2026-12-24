/** 📸️ Keeps what a failed step of a browser scenario leaves behind: the screen, everything the page said, and the model as the editor last wrote it, so the steps after it can go on without hiding it. */
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

export type Heard = Readonly<{ lines: string[]; models: Map<string, Uint8Array> }>;
/** 🧮️ How many console lines are kept; the oldest go first. */
export const HEARD_LINES = 4000;

/** 👂️ Collects console lines, page errors and the last archive written per document (the body of the store's own PUT) from the moment the page exists. */
export function listenTo(page: any): Heard {
  const lines: string[] = [], models = new Map<string, Uint8Array>();
  const say = (text: string) => { lines.push(`${new Date().toISOString().slice(11, 23)} ${text}`); if (lines.length > HEARD_LINES) lines.splice(0, lines.length - HEARD_LINES); };
  page.on("console", (line: any) => say(`${line.type()} ${line.text().slice(0, 4000)}`));
  page.on("pageerror", (error: Error) => say(`pageerror ${error.stack ?? error.message}`));
  page.context().on("request", (request: any) => {
    const url = new URL(request.url());
    if (request.method() !== "PUT" || url.pathname !== "/semio-backbone") return;
    const body = request.postDataBuffer();
    if (body) models.set(url.searchParams.get("documentId") ?? "unnamed", new Uint8Array(body));
  });
  return { lines, models };
}

/** 🗂️ A file name out of a document id. */
export const fileNameOf = (id: string): string => id.replace(/[^\w.-]+/gu, "_").slice(0, 80) || "unnamed";

/** 💾️ Writes the evidence of one failed step into `<out>/failures/<step>` and names the folder. A part that cannot be taken is said in the report, never thrown: evidence must not end a run. */
export async function keepEvidence(page: any, heard: Heard, out: string, step: string, findings: readonly string[]): Promise<string> {
  const folder = join(out, "failures", fileNameOf(step)), missing: string[] = [];
  await mkdir(folder, { recursive: true });
  const attempt = async (what: string, run: () => Promise<unknown>) => { try { await run(); } catch (error) { missing.push(`${what}: ${error instanceof Error ? error.message.split("\n")[0] : String(error)}`); } };
  await attempt("screen", () => page.screenshot({ path: join(folder, "screen.png") }));
  await attempt("page", async () => writeFile(join(folder, "page.json"), JSON.stringify(await page.evaluate(() => ({
    url: location.href, focus: document.activeElement?.outerHTML.slice(0, 200) ?? null,
    tool: [...document.querySelectorAll('[data-slot="window-tool-announcement"]')].map((element) => element.textContent).filter(Boolean),
    notices: [...document.querySelectorAll("[data-semio-transient-notice]")].map((element) => element.textContent),
  })), null, 2)));
  await writeFile(join(folder, "console.txt"), `${heard.lines.join("\n")}\n`);
  for (const [id, bytes] of heard.models) await writeFile(join(folder, `model-${fileNameOf(id)}.semio`), bytes);
  if (heard.models.size === 0) missing.push("model: the editor has not written any document yet");
  await writeFile(join(folder, "report.json"), `${JSON.stringify({ step, when: new Date().toISOString(), findings, missing }, null, 2)}\n`);
  return folder;
}
