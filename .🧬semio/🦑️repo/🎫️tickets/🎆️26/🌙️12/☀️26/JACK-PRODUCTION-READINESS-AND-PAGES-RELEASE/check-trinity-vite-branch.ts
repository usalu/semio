import assert from "node:assert/strict";
import { isAbsolute, join } from "node:path";
import { pathToFileURL } from "node:url";

const [root, mode] = process.argv.slice(2);
assert(root && isAbsolute(root) && ["cold", "ordinary", "guard-check"].includes(mode));
const config = "✏️s/🧑‍💻dev/🎭️variants/🔱️trinity/🏗️builder/🌐️vite/🟦️.ts";
const block = "Ordinary catalog inventory was reached";

if (mode === "cold") process.env.SEMIO_LOCAL_SITE = "1";
else delete process.env.SEMIO_LOCAL_SITE;
if (mode !== "ordinary") Bun.plugin({
  name: "hide-ordinary-catalog",
  setup(builder) {
    builder.onLoad({ filter: /[\\/]🧑‍💻dev[\\/]🧩️catalog[\\/](?:🤖️generated[\\/]|(?:📦️packages[\\/]🟦️typescript[\\/])?🏗️builder[\\/])/u }, () => {
      throw Error(block);
    });
  },
});
const load = () => import(pathToFileURL(join(root, config)).href);
if (mode === "guard-check") await assert.rejects(load, { message: block });
else assert.equal(typeof (await load()).default, "function");
console.log(JSON.stringify({ mode, loaded: mode !== "guard-check", ordinaryCatalogRefused: mode === "guard-check" }));
