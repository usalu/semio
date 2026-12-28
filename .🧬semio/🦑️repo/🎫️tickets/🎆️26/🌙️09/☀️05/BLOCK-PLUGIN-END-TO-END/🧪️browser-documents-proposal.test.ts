import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import fixture from "./🔣️browser-document-opt-in.json" with { type: "json" };
import { productionBrowserInputHash } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/⚙️inputs/🟦️.ts";
import { createBrowserDocumentWritersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🎟️writers/🟦️.ts";

test("the guarded proposed projection matches the language-neutral cases", async () => {
  const generator = await readFile(new URL("./🐍️prepare-browser-documents-patch.py", import.meta.url), "utf8");
  const source = /helper = '''([\s\S]*?)'''/u.exec(generator)?.[1];
  expect(source).toBeDefined();
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync(source!);
  const { siteBrowserDocumentEnvironmentV1 } = await import(`data:text/javascript;base64,${Buffer.from(code).toString("base64")}`);
  for (const row of fixture.cases) {
    if ("reject" in row) expect(() => siteBrowserDocumentEnvironmentV1(row.site, row.environment)).toThrow();
    else expect(siteBrowserDocumentEnvironmentV1(row.site, row.environment).VITE_S_BROWSER_STORE).toBe(row.expected);
  }
});

test("the real Vite input hash separates enabled and disabled public flags", async () => {
  expect(await productionBrowserInputHash(import.meta.dir, { VITE_S_BROWSER_STORE: "1" })).not.toBe(await productionBrowserInputHash(import.meta.dir, { VITE_S_BROWSER_STORE: "0" }));
});

test("the real writer fence omits the epoch for a follower and never releases its claim", async () => {
  let releases = 0;
  const writer = createBrowserDocumentWritersV1(async () => ({ claim: async () => ({ role: "viewer" as const }), epoch: () => undefined, release: () => { releases++; } }));
  const owner = { handle: {}, instanceId: 1 };
  let received: Parameters<Parameters<typeof writer.open>[3]>[0] | undefined;
  await writer.open("document", owner, new AbortController().signal, async binding => { received = binding; return true; });
  expect(received?.epoch).toBeUndefined();
  expect(writer.binding("document", owner).epoch).toBeUndefined();
  await writer.release(received!);
  expect(releases).toBe(0);
});

test("the same-tab fence refuses a second editor for an already held epoch", async () => {
  const writer = createBrowserDocumentWritersV1(async () => ({ claim: async () => ({ role: "editor" as const, epoch: 7 }), epoch: () => 7, release: () => {} }));
  const first = { handle: {}, instanceId: 1 }, second = { handle: {}, instanceId: 2 };
  const signal = new AbortController().signal;
  await writer.open("document", first, signal, async () => true);
  expect(await writer.open("document", second, signal, async () => true)).toBeNull();
  expect(writer.binding("document", first).epoch).toBe(7);
  expect(writer.binding("document", second).epoch).toBeUndefined();
});
