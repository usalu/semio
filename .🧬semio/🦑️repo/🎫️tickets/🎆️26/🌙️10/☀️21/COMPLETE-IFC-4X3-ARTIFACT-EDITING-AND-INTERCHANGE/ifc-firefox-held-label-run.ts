/** 🦊 Runs the stock Firefox smoke with an explicit loopback remote debugging port. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:net";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";

const server = createServer();
await new Promise<void>((ready, reject) => {
  server.once("error", reject);
  server.listen(0, "127.0.0.1", ready);
});
const address = server.address();
assert.ok(address && typeof address !== "string");
const driver = resolve(import.meta.dirname, "ifc-firefox-bidi-smoke.mjs");
const source = await readFile(driver, "utf8");
const anchor = '"--remote-debugging-port","0"';
const bound = "n<150;n++";
assert.equal(source.split(anchor).length, 2);
assert.equal(source.split(bound).length, 2);
let overlay = source.replace(anchor, '"--remote-debugging-port","' + address.port + '"').replace(bound, "n<400;n++");
for (const [flag, file, method, result] of [
  ["--r359-inch-keyboard", "ifc-firefox-r359-inch-keyboard.mjs", "checkInchKeyboard", "r359InchKeyboard"],
  ["--r359-large-column", "ifc-firefox-r359-large-column.mjs", "checkLargeColumn", "r359LargeColumn"],
  ["--r362-selected-hidden-sibling", "ifc-firefox-selected-hidden-sibling.mjs", "checkSelectedHiddenSibling", "r362SelectedHiddenSibling"],
  ["--held-label", "ifc-firefox-held-label.mjs", "checkHeldLabel", "heldLabel"],
]) {
  if (!process.argv.includes(flag)) continue;
  const followup = '  await snapshot();\n  console.log(JSON.stringify({modalHistory';
  assert.equal(overlay.split(followup).length, 2);
  const step = `  const ${result}=await followup(${JSON.stringify(flag)},async controls=>(await import(${JSON.stringify("./" + file)})).${method}(controls));\n  console.log(JSON.stringify({${result}}));\n`;
  overlay = overlay.replace(followup, step + followup);
}
plugin({ name: "stock-firefox-explicit-port", setup(builder) {
  builder.onLoad({ filter: /ifc-firefox-bidi-smoke[.]mjs$/u }, () => ({
    contents: overlay, loader: "js", resolveDir: import.meta.dirname,
  }));
}});
await new Promise<void>((ready, reject) => server.close(error => error ? reject(error) : ready()));
await import(pathToFileURL(driver).href);
