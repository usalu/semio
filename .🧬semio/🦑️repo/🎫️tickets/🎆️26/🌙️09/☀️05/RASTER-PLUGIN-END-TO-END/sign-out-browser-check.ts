/** 🌐️ The persistence request and the sign-out question in headless Chromium: the real `HubWorkspace` over the real fetch port
 * with a faked `request`, the real durable outbox in IndexedDB. Run from the repository root with `bun <this file>`. */
import { chromium, type Page } from "playwright";
import { rm } from "node:fs/promises";
import { resolve } from "node:path";

const os = resolve("🧰️framework/🛍️products/💻️os/🔨️modules");
const elements = `${os}/📺️renderer/🧑‍🎨engine/🧱️elements`;
const outbox = `${os}/🏪️store/👷️worker/📮️hub-outbox`;
const generated = resolve(import.meta.dir, "🗑️generated", "sign-out");
await rm(generated, { recursive: true, force: true });
await Bun.write(
  `${generated}/entry.tsx`,
  `import * as React from "${elements}/⚛️react-port/🟦️.ts";
import { createRoot } from "react-dom/client";
import { uiI18n } from "@semio-tech/ui-react";
import { HubWorkspace } from "${elements}/🔗️HubConnection/🏛️workspace/🟦️.tsx";
import { createHubConnectionFetchPortV1, hubConnectionCapabilityCellV1 } from "${elements}/🔗️HubConnection/🛰️fetch-port/🟦️.ts";
import { notePendingEdits } from "${outbox}/📄️page/🟦️.ts";
import { durableOutbox } from "${outbox}/🗄️durable/🟦️.ts";
const authority = JSON.stringify({ schema: "semio.directory.session-authority.v1", sessionBindingSha256: "1".repeat(64), authorizationGeneration: 1, userId: "user-one", email: "person@example.test", displayName: "Person", expiresAt: 4102444800000, sessionKind: "external" });
const requests: string[] = [];
const mount = (locale: string) => {
  const port = createHubConnectionFetchPortV1({
    request: async (url, init) => {
      requests.push(init.method + " " + new URL(url).pathname);
      const body = url.endsWith("/auth/sessions/me") && init.method === "GET" ? authority : "";
      return { status: 200, text: async () => body, headers: { get: () => null } };
    },
    storage: null, bootstrapOrigin: location.origin, deviceInstanceId: "device", clientClass: "browser" as never,
    parseSpaces: () => [], sealCommand: () => { throw new Error("unused"); },
    capability: hubConnectionCapabilityCellV1({ token: "session.v1." + "a".repeat(32) + "." + "b".repeat(64), userId: "user-one" }),
  });
  void uiI18n.changeLanguage(locale);
  const host = document.body.appendChild(document.createElement("main"));
  createRoot(host).render(React.createElement(HubWorkspace, { port, locale, activeSpaceId: null, onlineUserIds: [], onOpenSpace: () => undefined, onClose: () => undefined } as never));
};
const writer = () => durableOutbox({ factory: indexedDB }).writer({ user: "user-one", document: "hub/space/document" });
const seed = async (ids: string[]) => { const bound = writer(); bound.append(ids.map((id) => ({ id, dependencies: [], payload: id }))); await bound.close(); };
Object.assign(window, { api: { mount, seed, notePendingEdits, requests, count: () => durableOutbox({ factory: indexedDB }).count("user-one") } });
`,
);
const built = await Bun.build({ entrypoints: [`${generated}/entry.tsx`], target: "browser", format: "esm", define: { "process.env.NODE_ENV": '"production"', "import.meta.env.DEV": "false" }, throw: false, plugins: [{ name: "assets", setup(build) {
  build.onResolve({ filter: /^node:|\?url$/ }, (args) => ({ path: args.path, namespace: "stub" }));
  build.onLoad({ filter: /.*/, namespace: "stub" }, () => ({ contents: "export default '';", loader: "js" }));
} }] });
if (!built.success) throw new AggregateError(built.logs, built.logs.join("\n"));
const code = `globalThis.__promiseAll = (values) => Promise.all(values);\n${await built.outputs.find((output) => output.kind === "entry-point")!.text()}`;

const browser = await chromium.launch();
const open = async (locale?: string): Promise<Page> => {
  const context = await browser.newContext();
  await context.route("https://shell.test/**", (route) =>
    route.request().url().endsWith("/entry.js") ? route.fulfill({ contentType: "text/javascript", body: code }) : route.fulfill({ contentType: "text/html", body: '<!doctype html><title>shell</title><script type="module" src="/entry.js"></script>' }),
  );
  await context.addInitScript(() => {
    const calls: number[] = [];
    Object.assign(window, { persistCalls: calls });
    navigator.storage.persisted = async () => false;
    navigator.storage.persist = async () => (calls.push(Date.now()), true);
  });
  const page = await context.newPage();
  page.on("pageerror", (error) => console.log("page error", error.message));
  await page.goto("https://shell.test/");
  await page.waitForFunction(() => "api" in window);
  if (locale) await page.evaluate((locale) => (window as any).api.mount(locale), locale);
  return page;
};

let failed = 0;
const check = (name: string, actual: unknown, expected: unknown) => {
  const same = JSON.stringify(actual) === JSON.stringify(expected);
  failed += same ? 0 : 1;
  console.log(same ? "pass" : `FAIL ${JSON.stringify(actual)} != ${JSON.stringify(expected)}`, name);
};
const persisted = (page: Page) => page.evaluate(() => (window as any).persistCalls.length);
const note = (page: Page, edits: number) => page.evaluate((edits) => (window as any).api.notePendingEdits("hub/space/document", edits, true), edits);
const count = (page: Page) => page.evaluate(() => (window as any).api.count());
const signOuts = (page: Page) => page.evaluate(() => (window as any).api.requests.filter((request: string) => !request.startsWith("GET")).length);
const focused = (page: Page) => page.evaluate(() => document.activeElement?.textContent ?? "");

{
  const page = await open();
  check("persist: not at load", await persisted(page), 0);
  await note(page, 0);
  check("persist: not without a pending edit", await persisted(page), 0);
  await note(page, 2);
  await note(page, 3);
  await page.waitForTimeout(100);
  check("persist: once, at the first pending edit", await persisted(page), 1);
  await page.context().close();
}

for (const [locale, words] of [
  ["en", { signOut: "Sign out", title: "Changes not sent yet", stay: "Stay signed in and sync", discard: "Discard changes and sign out" }],
  ["de", { signOut: "Abmelden", title: "Änderungen noch nicht gesendet", stay: "Angemeldet bleiben und synchronisieren", discard: "Änderungen verwerfen und abmelden" }],
] as const) {
  const page = await open(locale);
  await page.evaluate(() => (window as any).api.seed(["e1", "e2", "e3"]));
  const signOut = page.getByRole("button", { name: words.signOut, exact: true });
  await signOut.focus();
  await page.keyboard.press("Enter");
  const dialog = page.getByRole("alertdialog", { name: words.title });
  await dialog.waitFor();
  const description = await dialog.evaluate((node) => document.getElementById(node.getAttribute("aria-describedby")!)!.textContent!);
  check(`${locale}: named dialog says how many`, [description.includes("3"), await signOuts(page)], [true, 0]);
  check(`${locale}: focus starts on staying`, await focused(page), words.stay);
  const round = [];
  for (let at = 0; at < 3; at++) {
    await page.keyboard.press("Tab");
    round.push(await focused(page));
  }
  check(`${locale}: Tab stays inside`, round, [words.discard, words.stay, words.discard]);
  check(`${locale}: the rest is hidden from assistive technology`, await page.getByRole("button", { name: words.signOut, exact: true }).count(), 0);
  await page.keyboard.press("Escape");
  await dialog.waitFor({ state: "detached" });
  check(`${locale}: Escape stays signed in and keeps the edits`, [await count(page), await signOuts(page), await focused(page)], [3, 0, words.signOut]);
  await page.keyboard.press("Enter");
  await dialog.waitFor();
  await page.keyboard.press("Enter");
  await dialog.waitFor({ state: "detached" });
  check(`${locale}: Enter on stay keeps them`, [await count(page), await signOuts(page)], [3, 0]);
  await signOut.click();
  await page.getByRole("button", { name: words.discard }).focus();
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => (window as any).api.requests.some((request: string) => !request.startsWith("GET")));
  check(`${locale}: discarding empties the outbox and signs out`, [await count(page), await signOuts(page)], [0, 1]);
  await page.context().close();
}

{
  const page = await open("en");
  await page.getByRole("button", { name: "Sign out", exact: true }).click();
  await page.waitForFunction(() => (window as any).api.requests.some((request: string) => !request.startsWith("GET")));
  check("nothing pending: signs out without asking", await page.getByRole("alertdialog").count(), 0);
  await page.context().close();
}

await browser.close();
await rm(generated, { recursive: true, force: true });
process.exit(failed ? 1 : 0);
