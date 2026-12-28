/** 📥️ Runs the authored document media refusal against the real channel adapter. */
import * as bun from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { createTurnOutcomeBroadcast } from "@semio-tech/framework";

const engine = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const fromEngine = (relative) => import(pathToFileURL(resolve(engine, relative)).href);
const [{ adaptPluginHandle }, { registerDocumentPackWireAdapterTests }] = await Promise.all([
  fromEngine("🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts"),
  fromEngine("🧪️tests/📦️document-pack-wire-adapter/🟦️.tsx"),
]);
const focus = "preserves a structured media import refusal";
const it = (name, body) => { if (name === focus) bun.it(name, body); };
await registerDocumentPackWireAdapterTests({ ...bun, it }, { adaptPluginHandle, createTurnOutcomeBroadcast }, {});
