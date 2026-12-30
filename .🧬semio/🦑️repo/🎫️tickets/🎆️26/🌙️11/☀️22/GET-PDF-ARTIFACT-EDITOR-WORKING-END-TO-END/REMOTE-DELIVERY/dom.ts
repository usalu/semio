/** 🌐️ The browser globals `bun test` needs where vitest would build a jsdom environment. */
import { JSDOM } from "/Users/ueli/Documents/semio/node_modules/jsdom/lib/api.js";
const dom = new JSDOM("<!doctype html><body></body>", { url: "http://localhost/" });
for (const key of ["window", "document", "navigator", "HTMLElement", "Node", "Element", "localStorage", "sessionStorage", "MutationObserver", "getComputedStyle", "location", "self"]) Object.defineProperty(globalThis, key, { value: key === "window" || key === "self" ? dom.window : (dom.window as any)[key], configurable: true, writable: true });
