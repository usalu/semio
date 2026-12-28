import assert from "node:assert/strict";
import { resolveConfig } from "vite";
import { siteStorageDefinesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts";
import drawSite from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🌐️site/🔣️.json" with { type: "json" };

const source = "export const read = (name) => import.meta.env?.[name] || undefined;";

for (const {environment, expected} of [
  {environment: {SEMIO_STATIC_SITE: "1"}, expected: ["1", "/@browser"]},
  {environment: {S_DATA_DIR: "/custom"}, expected: [undefined, "/custom"]},
]) {
  const define = siteStorageDefinesV1("build", drawSite, environment);
  const config = await resolveConfig({configFile: false, define, logLevel: "silent"}, "build", "production", "production");
  const plugin = config.plugins.find(plugin => plugin.name === "vite:define");
  assert(plugin);
  const transform = typeof plugin.transform === "function" ? plugin.transform : plugin.transform.handler;
  const rs = await transform.call({environment: {config: {...config, consumer: "client"}}}, source, "storage.js");
  assert(rs?.code);
  const {read} = await import("data:text/javascript;base64," + Buffer.from(rs.code).toString("base64"));
  assert.deepEqual([read("VITE_S_BROWSER_STORE"), read("VITE_S_DATA_DIR")], expected);
}

console.log("Vite browser storage defines passed both dynamic reads.");
