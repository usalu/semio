import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { ImageView } from "../../../../🗣️Interpreter/🔤️display-views/🟦️.tsx";
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1 } from "../../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { useWorldSceneImagePublication, useWorldSceneImageSource } from "../🟦️.ts";
import fixture from "./owners.json";

const a = [{ id: "image-0", image: fixture.imageA }], b = [{ id: "image-0", image: fixture.imageB }];
function Surface({ records }: { records: typeof a }) { useWorldSceneImagePublication(records); return null; }
function Picture({ name, src = "scene-image:image-0" }: { name: string; src?: string }) {
  const value = useWorldSceneImageSource(src);
  return <span data-testid={name}>{value ?? "missing"}</span>;
}
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

it("binds scene names to the document of both publisher and image", () => {
  const owners = new LocalDocumentOwnerRegistryV1(), first = owners.acquire(fixture.first), second = owners.acquire(fixture.second);
  let serial = 0;
  const revoke = vi.fn();
  vi.stubGlobal("URL", Object.assign(class extends URL {}, { createObjectURL: vi.fn(() => "blob:owner-" + ++serial), revokeObjectURL: revoke }));
  const view = render(<>
    <LocalDocumentOwnerContext.Provider value={first}><Surface records={a} /><Picture name="first" /><ImageView record={{ id: 1, key: "thumbnail", component: { type: "image", src: "scene-image:image-0", alt: "thumbnail" } } as never} store={undefined as never} /></LocalDocumentOwnerContext.Provider>
    <LocalDocumentOwnerContext.Provider value={first}><Picture name="same" /></LocalDocumentOwnerContext.Provider>
    <LocalDocumentOwnerContext.Provider value={second}><Surface records={b} /><Picture name="second" /></LocalDocumentOwnerContext.Provider>
    <Picture name="unowned" /><Picture name="external" src="https://example.test/a.png" />
  </>);
  const value = (name: string) => view.container.querySelector(`[data-testid="${name}"]`)!.textContent;
  const firstUrl = value("first"), secondUrl = value("second");
  expect(firstUrl).toMatch(/^blob:owner-/); expect(value("same")).toBe(firstUrl);
  expect(view.container.querySelector("img")!.getAttribute("src")).toBe(firstUrl);
  expect(secondUrl).toMatch(/^blob:owner-/); expect(secondUrl).not.toBe(firstUrl);
  expect(value("unowned")).toBe("missing");
  expect(value("external")).toBe("https://example.test/a.png");
  act(() => owners.retire(fixture.first));
  expect(value("first")).toBe("missing");
  expect(view.container.querySelector("img")!.getAttribute("src")).toBeNull();
  expect(value("same")).toBe("missing");
  expect(value("second")).toBe(secondUrl);
  expect(revoke).toHaveBeenCalledWith(firstUrl);
  view.unmount(); expect(revoke).toHaveBeenCalledWith(secondUrl);
});
