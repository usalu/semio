import assert from "node:assert/strict";

type SplitFile = { readonly path: string; readonly load: string; readonly parts: readonly { readonly path: string; readonly bytes: number }[] };

/** 🧩 Selects a real concrete extension part that startup cannot have fetched. */
export function selectDeferredWorkshopPart(files: readonly SplitFile[]): string {
  const startup = new Set(files.filter(file => file.load === "startup").flatMap(file => file.parts.map(part => part.path)));
  const part = files.filter(file => file.load === "on-demand" && decodeURIComponent(file.path).includes("process-extension-concrete/"))
    .flatMap(file => file.parts).find(part => part.bytes > 0 && !startup.has(part.path));
  assert.ok(part, "Process requires a distinct nonempty deferred Concrete Workshop core part");
  return part.path;
}
