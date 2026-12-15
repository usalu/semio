import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
const source = readFileSync(new URL("./wfc-browser-scenario.ts", import.meta.url), "utf8");
const match = source.match(/export function importNoticeOutcome\(\{ filename, locale \}: \{ filename: string; locale: string \}\): string \| null \{([\s\S]*?)\n\}/u);

test.each([["en", "Opened “example.semio-archive” as a new document.", "“example.semio-archive” could not be opened as a document.", "Close"], ["de", "„example.semio-archive“ als neues Dokument geöffnet.", "„example.semio-archive“ konnte nicht als Dokument geöffnet werden.", "Schließen"]])("exact %s notice code and filename with direct Close button", (locale, opened, refused, close) => {
  expect(match).not.toBeNull();
  const script = new Bun.Transpiler({ loader: "ts" }).transformSync("function read({filename, locale}: {filename: string; locale: string}): string | null {" + match![1] + "\n}\nreturn read({filename,locale});");
  const read = new Function("document", "filename", "locale", script);
  const notice = (code: string, text: string) => { const dom = new JSDOM(`<div data-notice-code="${code}">${text}<button aria-label="${close}: ${text}">${close}</button></div>`); dom.window.Element.prototype.getClientRects = () => ([{}] as unknown as DOMRectList); return dom.window.document; };
  expect(read(notice("shell.documentTransfer.imported", opened), "example.semio-archive", locale)).toBe("opened");
  expect(read(notice("shell.documentTransfer.import-failed", refused), "example.semio-archive", locale)).toBe("refused");
  expect(read(notice("shell.documentTransfer.imported", opened), "other.semio-archive", locale)).toBeNull();
  expect(read(notice("shell.documentTransfer.import-failed", opened), "example.semio-archive", locale)).toBeNull();
  expect(read(notice("other", opened), "example.semio-archive", locale)).toBeNull();
});
