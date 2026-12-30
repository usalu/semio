/** 🫙️ Which fresh documents open their example by themselves. */
import { expect, test } from "bun:test";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { keptShownExampleV1, writeShownExampleV1 } from "../../../../🏛️ShellHost/🖼️shown-example/🟦️.ts";
import { lastDocumentKeyV1 } from "../../../../🏛️ShellHost/🗂️local-documents/🟦️.ts";
import { bootsExampleV1, namedBootExampleV1 } from "../../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

test("the website starts with an empty document", () => {
  for (const row of law.cases) expect([row.name, bootsExampleV1(row.hostMode, row.initialized, row.staticSite)]).toEqual([row.name, row.boots]);
});

test("a website whose first document is an example names it and loads nothing", () => {
  const offered = law.offered.map((id) => ({ id }));
  for (const row of law.named) expect([row.name, namedBootExampleV1(row.hostMode, row.initialized, row.staticSite, row.declared ?? undefined, offered, row.kept)]).toEqual([row.name, row.named]);
});

test("the kept name belongs to the document the next load brings back", () => {
  const tab = createMemoryStoragePort(), storage = createMemoryStoragePort();
  const kept = () => keptShownExampleV1([tab, storage], storage, "block", "editor");
  writeShownExampleV1(storage, "block", "editor", "capsule");
  expect(kept()).toBeNull();
  storage.set(lastDocumentKeyV1("block", "editor"), JSON.stringify({ documentId: "a", path: "/a" }));
  expect(kept()).toBe("capsule");
  writeShownExampleV1(storage, "block", "editor", "");
  expect(kept()).toBe("");
});
