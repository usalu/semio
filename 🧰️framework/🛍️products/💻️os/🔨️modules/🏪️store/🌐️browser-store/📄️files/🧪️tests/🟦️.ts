/** 📂️ Law: a picker is only given extensions the browser takes, a picker that cannot open is replaced by the upload field or a
 * download, and cancelling stays cancelling. */
import { expect, test } from "bun:test";
import { openBrowserFileV1, pickerExtensionV1, pickerTypesV1, saveBrowserFileV1, type FileKindV1 } from "../🟦️.ts";

const own: FileKindV1 = { description: "Drawing", mime: "application/x-semio-document", extension: ".semio-document" };
const svg: FileKindV1 = { description: "SVG", mime: "image/svg+xml", extension: ".svg" };
const fault = (name: string) => Object.assign(new Error(name), { name });

const page = (failure: Error) => {
  const given: unknown[] = [], clicked: string[] = [];
  const element = () => {
    const listeners = new Map<string, () => void>(), node = { type: "", accept: "", href: "", download: "", files: [] as File[], addEventListener: (name: string, run: () => void) => void listeners.set(name, run), remove: () => {}, click: () => { clicked.push(node.download || node.accept); listeners.get("cancel")?.(); } };
    return node;
  };
  const refuse = async (options: unknown) => { given.push(options); throw failure; };
  return { host: { document: { createElement: element, body: { append: () => {} } } as unknown as Document, showOpenFilePicker: refuse, showSaveFilePicker: refuse }, given, clicked };
};

test("every extension a picker gets is one it takes", () => {
  expect([".svg", ".semio", ".tar.gz", ".c++", ".semio-document", ".a_b", "svg", ".end.", ".0123456789abcdef"].map(pickerExtensionV1)).toEqual([true, true, true, true, false, false, false, false, false]);
  for (const kinds of [[own], [svg], [svg, own]]) for (const type of pickerTypesV1(kinds).types ?? []) for (const extensions of Object.values(type.accept)) expect(extensions.every(pickerExtensionV1)).toBe(true);
  expect([pickerTypesV1([own]), pickerTypesV1([svg]).types?.length]).toEqual([{}, 1]);
});

test("a picker that does not open gives way to the upload field and the download", async () => {
  const run = page(fault("TypeError"));
  expect(await openBrowserFileV1(run.host, [own])).toBeNull();
  expect(await saveBrowserFileV1(run.host, "a", new Uint8Array([1]), own)).toBe(true);
  expect(run.clicked).toEqual([".semio-document", "a.semio-document"]);
  expect(run.given).toEqual([{ multiple: false }, { suggestedName: "a.semio-document" }]);
});

test("a cancelled picker stays cancelled", async () => {
  const run = page(fault("AbortError"));
  expect([await openBrowserFileV1(run.host, [own]), await saveBrowserFileV1(run.host, "a", new Uint8Array([1]), own), run.clicked]).toEqual([null, false, []]);
});
