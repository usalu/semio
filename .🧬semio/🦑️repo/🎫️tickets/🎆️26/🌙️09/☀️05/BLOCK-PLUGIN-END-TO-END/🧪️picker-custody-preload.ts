import { mock } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = resolve(import.meta.dir, "🗑️generated/picker-stage/tree");
const modulePath = resolve(root, "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/original-media.ts");
const base = await import("@semio-tech/framework/browser-bundle/action-handoff");
const media = await import(pathToFileURL(modulePath).href);
mock.module("@semio-tech/framework/browser-bundle/action-handoff", () => ({ ...base, ...media }));
