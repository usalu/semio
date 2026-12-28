/** 🪟️ Provides a DOM for the ShellHost file-drop contract tests. */
import { JSDOM } from "jsdom";

const { window } = new JSDOM("<!doctype html><body></body>");
Object.defineProperty(globalThis, "document", { value: window.document, configurable: true });
