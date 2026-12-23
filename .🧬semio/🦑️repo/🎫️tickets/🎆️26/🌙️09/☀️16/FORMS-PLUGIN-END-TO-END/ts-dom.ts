/** 🪟️ Gives light test runs the DOM globals that the repository's React suites get from their runner. */
import { JSDOM } from "jsdom";

const { window } = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost/", pretendToBeVisual: true });
for (const key of Object.getOwnPropertyNames(window)) if (!(key in globalThis)) Object.defineProperty(globalThis, key, { configurable: true, writable: true, value: (window as never)[key] });
for (const key of ["window", "document", "navigator", "Event", "KeyboardEvent", "EventTarget", "HTMLElement"]) Object.defineProperty(globalThis, key, { configurable: true, writable: true, value: key === "window" ? window : (window as never)[key] });
Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
