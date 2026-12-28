/** 🌍️ A browser document before Testing Library binds its queries. */
import { JSDOM } from "jsdom";
const { window } = new JSDOM("<!doctype html><body></body>", { url: "https://editor.test/", pretendToBeVisual: true });
for (const name of ["window", "document", "navigator", "location", "history", "HTMLElement", "HTMLInputElement", "Element", "Node", "Event", "EventTarget", "CustomEvent", "KeyboardEvent", "MouseEvent", "MutationObserver", "getComputedStyle", "requestAnimationFrame", "cancelAnimationFrame", "localStorage", "sessionStorage"]) {
  Object.defineProperty(globalThis, name, { configurable: true, writable: true, value: Reflect.get(window, name) });
}
Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
