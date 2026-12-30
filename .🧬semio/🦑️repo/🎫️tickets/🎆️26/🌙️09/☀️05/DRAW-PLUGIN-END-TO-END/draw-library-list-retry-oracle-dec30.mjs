import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { JSDOM } from "jsdom";

const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/";
const source = await readFile(base + "🟦️.tsx", "utf8");
const schema = JSON.parse(await readFile(base + "🧬️schema/🔣️.json", "utf8"));
const cases = JSON.parse(await readFile(base + "🧪️tests/🧫️fixtures/list-retry.json", "utf8"));
const start = source.indexOf("  const reload = React.useCallback(async () => {");
const end = source.indexOf("\n  }, [library]);", start);
assert(start >= 0 && end > start);
const body = source.slice(source.indexOf("\n", start) + 1, end);
const makeReload = new Function("generation", "library", "setDocuments", "setUnreadable", "return async () => {" + body + "\n}");
assert(source.includes('button("retry-list", text("tryAgain"), () => void reload()'), "Retry action must invoke the library reload");
for (const row of cases) {
  const dom = new JSDOM('<div role="alert"><span></span><button></button></div>');
  const document = dom.window.document, button = document.querySelector("button");
  const words = schema.definitions.Words.const;
  let failing = true, count = 0, unreadable = false, documents = null, pending;
  const library = {list: async options => { count++; if (failing) throw Error("storage unavailable"); return options?.deleted ? [] : [{id:"recovered"}]; }};
  const reload = makeReload({current:0}, library, value => {documents = value;}, value => {unreadable = value;});
  await reload(); assert.equal(unreadable,true); assert.equal(count,2);
  button.textContent = words.tryAgain[row.locale];
  button.addEventListener("click", () => { pending = reload(); });
  failing = false; button.click(); await pending;
  assert.equal(unreadable,false); assert.equal(documents.kept[0].id,"recovered"); assert.equal(count,4);
  assert.equal(button.textContent,row.label); dom.window.close();
}
console.log(`Checked ${cases.length} localized list-retry callback cases`);
