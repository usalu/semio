import { JSDOM } from "jsdom";
const { window } = new JSDOM();
globalThis.DOMRect = window.DOMRect;
globalThis.window = window;
globalThis.document = window.document;
globalThis.HTMLElement = window.HTMLElement;
