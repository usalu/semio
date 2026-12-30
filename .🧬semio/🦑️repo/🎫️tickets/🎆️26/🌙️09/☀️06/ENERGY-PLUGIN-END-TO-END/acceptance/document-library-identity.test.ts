/** 🪪️ Checks that document actions follow a stable ID when another tab reorders the library. */
import {expect, test} from "bun:test";
import {runInNewContext} from "node:vm";
import {JSDOM} from "jsdom";
import cssesc from "cssesc";
import {openDocument} from "./document-library.ts";
import type {Context} from "./lib.ts";
import cases from "./document-library-identity.json";

for (const {requested, other, clicked} of cases) test(`opens the exact document ${requested} after a row reorder`, async () => {
  const {window} = new JSDOM("<section data-semio-document-library></section>");
  try {
    const section = window.document.querySelector("section")!;
    const invoked: string[] = [];
    for (const id of [requested, other]) {
      const row = window.document.createElement("div");
      const button = window.document.createElement("button");
      row.setAttribute("data-semio-document-id", id);
      button.setAttribute("data-semio-action", "open");
      button.addEventListener("click", () => invoked.push(id));
      row.append(button);
      section.append(row);
    }
    const reorder = () => section.append(section.firstElementChild!);
    function locate(read: () => Element[]) {
      return {
        locator: (selector: string) => locate(() => read().flatMap(node => Array.from(node.querySelectorAll(selector)))),
        first: () => locate(() => read().slice(0, 1)),
        nth: (index: number) => locate(() => read().slice(index, index + 1)),
        count: async () => read().length,
        getAttribute: async (name: string) => {const result = read()[0]?.getAttribute(name); reorder(); return result;},
        click: async () => {
          const button = read()[0];
          if (!(button instanceof window.HTMLButtonElement)) throw Error("Missing document action");
          button.click();
        },
      };
    }
    const page = {
      locator: (selector: string) => locate(() => Array.from(window.document.querySelectorAll(selector))),
      evaluate: async (body: (id: string) => string, id: string) => {
        const result = runInNewContext(`(${body.toString()})(id)`, {id, CSS: {escape: (value: string) => cssesc(value, {isIdentifier: true})}});
        reorder();
        return result;
      },
    };
    expect(await openDocument({page} as Context, requested)).toBe(true);
    expect(invoked).toEqual([clicked]);
  } finally {window.close();}
});
