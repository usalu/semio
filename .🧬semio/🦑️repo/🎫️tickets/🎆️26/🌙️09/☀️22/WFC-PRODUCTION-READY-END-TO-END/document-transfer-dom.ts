import { JSDOM } from "jsdom";

const { window } = new JSDOM("<!doctype html><html><body></body></html>");
Object.assign(globalThis, { window, document: window.document, HTMLElement: window.HTMLElement, Node: window.Node, Element: window.Element, MutationObserver: window.MutationObserver, getComputedStyle: window.getComputedStyle.bind(window) });
