/** 🧪️ Explicit recovery releases the cover for the abandoned folder record. */
import { expect, test } from "bun:test";
import { createDocumentOpeningV1 } from "../🟦️.ts";
import fixture from "./🔣️release.json";

test("only recovery of the held document releases its failed opening cover", () => {
  const opening = createDocumentOpeningV1(() => 0);
  const original = Uint8Array.from(fixture.original);
  opening.failed(fixture.folderDocument, original);
  opening.opened(fixture.folderDocument);
  opening.released(fixture.keptDocument);
  expect(opening.get()).toEqual({ kind: "failed", documentId: fixture.folderDocument, original });
  opening.released(fixture.folderDocument);
  expect(opening.get()).toBeNull();
  opening.loading(fixture.keptDocument);
  expect(opening.held(fixture.keptDocument)).toBe(true);
});

test("unchanged progress does not redraw the document opening cover", () => {
  const opening = createDocumentOpeningV1(() => 0);
  const published: number[][] = [];
  const unsubscribe = opening.subscribe(() => {
    const state = opening.get();
    if (state?.kind === "loading") published.push([state.completed, state.total]);
  });
  opening.loading(fixture.folderDocument);
  for (const [completed, total] of fixture.progress) opening.counted(fixture.folderDocument, completed!, total!);
  expect(published).toEqual(fixture.publishedProgress);
  const original = Uint8Array.from(fixture.original);
  opening.loading(fixture.folderDocument, { original });
  expect(opening.get()).toMatchObject({ original });
  expect(published).toHaveLength(fixture.publishedProgress.length + 1);
  unsubscribe();
});
