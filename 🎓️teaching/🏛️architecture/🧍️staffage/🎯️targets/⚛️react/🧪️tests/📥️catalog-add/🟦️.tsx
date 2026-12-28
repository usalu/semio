/** 📥️ Catalog context placement preserves the reader's route and fetches only the selected asset. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { VIEWS, type Asset, type Manifest } from "@teaching/staffage";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { ArchiveStore, memoryStorage, TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { CatalogStore } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { placeAllEvents } from "../../🔨️modules/⭐️collections/🧮️actions/🟦️.ts";
import { AssetCard } from "../../🔨️modules/🗃️browse/🟦️.tsx";

vi.mock("../../🔨️modules/🖼️previews/🟦️.tsx", async (original) => ({ ...(await original<Record<string, unknown>>()), RowPreview: () => null }));
vi.mock("../../🔨️modules/🖼️previews/🏞️stills/🟦️.tsx", () => ({ AssetStill: () => null }));
vi.mock("@semio-tech/ui-react/chrome", async (original) => ({ ...(await original<Record<string, unknown>>()), Icon: () => null }));
afterEach(() => cleanup());
const walker: Asset = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🧫️fixtures/🚶️reference-walker/🔣️.json"), "utf8"));
const manifest = { $schema: "", version: "semio.staffage/v2", categories: [{ id: "humans", emoji: "", title: { en: "Humans", de: "Menschen" }, description: { en: "h", de: "h" }, folder: "humans" }], collections: [], entries: [{ id: walker.id, category: "humans", title: walker.title, heightM: walker.dimensions.heightM, widthM: walker.dimensions.widthM, powerW: 0, poses: [], clips: [], representations: {}, symbols: [], styles: [], analytics: [], exports: [], distinction: walker.summary, completion: "authored" }] } as unknown as Manifest;
const entry = manifest.entries[0]!;
const setup = async (load: (signal?: AbortSignal) => Promise<{ asset: Asset } | null>, ready = false) => {
  const asset = vi.fn((_category, _id, signal) => load(signal));
  const category = vi.fn(async () => null);
  const catalog = new CatalogStore({ manifest: async () => manifest, category, asset }, () => []);
  await catalog.loadManifest();
  if (ready) { await catalog.loadAsset(entry, new AbortController().signal); asset.mockClear(); }
  const store = new ArchiveStore(memoryStorage(), VIEWS);
  window.location.hash = "#/all?q=walker";
  render(<ArchiveProvider language="en" t={translator("en")} catalog={catalog} store={store}><AssetCard row={ready ? { entry, status: "ready", asset: walker } : { entry, status: "pending" }} /></ArchiveProvider>);
  fireEvent.click(screen.getByRole("button", { name: "Actions for Reference walker" }));
  return { asset, category, store, catalog };
};

it("places a loaded card once, announces success and preserves the catalog address", async () => {
  const { store, asset } = await setup(async () => ({ asset: walker }), true);
  const expected = placeAllEvents([walker], store.getSnapshot().playground, () => "expected");
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  await waitFor(() => expect(store.getSnapshot().playground.placements.map((item) => item.asset)).toEqual([walker.id]));
  const placement = expected.find((event) => event.type === "placement-added");
  expect(placement?.type).toBe("placement-added");
  if (placement?.type === "placement-added") expect(store.getSnapshot().playground.placements[0]).toMatchObject({ ...placement.placement, id: expect.any(String) });
  expect(window.location.hash).toBe("#/all?q=walker");
  expect(asset).not.toHaveBeenCalled();
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("button", { name: "Actions for Reference walker" })));
  expect(await screen.findByText("Reference walker was added to the playground.")).toBeTruthy();
});

it("loads the requested pending asset with cancellable progress", async () => {
  let finish!: (value: { asset: Asset } | null) => void;
  const { store, asset, category } = await setup(() => new Promise((resolve) => { finish = resolve; }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  expect(await screen.findByRole("progressbar")).toBeTruthy();
  expect(asset).toHaveBeenCalledTimes(1);
  expect(category).not.toHaveBeenCalled();
  finish({ asset: walker });
  await waitFor(() => expect(store.getSnapshot().playground.placements).toHaveLength(1));
});

it("cancels a pending placement without adding it", async () => {
  let finish!: (value: { asset: Asset } | null) => void;
  const { store } = await setup(() => new Promise((resolve) => { finish = resolve; }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
  finish({ asset: walker });
  await waitFor(() => expect(store.getSnapshot().playground.placements).toHaveLength(0));
});


it("reports a failed load and permits a successful retry", async () => {
  let calls = 0;
  const { store, asset } = await setup(async () => { if (++calls === 1) throw new Error("offline"); return { asset: walker }; });
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  expect(await screen.findByText("Reference walker could not be added to the playground.")).toBeTruthy();
  expect(store.getSnapshot().playground.placements).toHaveLength(0);
  fireEvent.click(screen.getByRole("button", { name: "Actions for Reference walker" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  await waitFor(() => expect(store.getSnapshot().playground.placements).toHaveLength(1));
  expect(asset).toHaveBeenCalledTimes(2);
});

it("requests a pending house alone through the individual source", async () => {
  const house = { ...walker, id: "fixture-house", category: "houses" as const, title: { en: "Fixture house", de: "Testhaus" } };
  const houseEntry = { ...entry, id: house.id, category: "houses" as const, title: house.title };
  const houseManifest = { ...manifest, categories: [{ ...manifest.categories[0]!, id: "houses" as const, folder: "houses" }], entries: [houseEntry] };
  const asset = vi.fn(async (_category, _id, _signal) => ({ asset: house }));
  const category = vi.fn(async () => null);
  const catalog = new CatalogStore({ manifest: async () => houseManifest, category, asset }, () => []);
  await catalog.loadManifest();
  const store = new ArchiveStore(memoryStorage(), VIEWS);
  render(<ArchiveProvider language="en" t={translator("en")} catalog={catalog} store={store}><AssetCard row={{ entry: houseEntry, status: "pending" }} /></ArchiveProvider>);
  fireEvent.click(screen.getByRole("button", { name: "Actions for Fixture house" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  await waitFor(() => expect(store.getSnapshot().playground.placements.map((item) => item.asset)).toEqual([house.id]));
  expect(asset).toHaveBeenCalledTimes(1);
  expect(asset.mock.calls[0]?.[1]).toBe(house.id);
  expect(category).not.toHaveBeenCalled();
});


it("uses the latest playground state and rejects a duplicate in-flight request", async () => {
  let finish!: (value: { asset: Asset } | null) => void;
  const { store, asset } = await setup(() => new Promise((resolve) => { finish = resolve; }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  await screen.findByRole("progressbar");
  fireEvent.click(screen.getByRole("button", { name: "Actions for Reference walker" }));
  expect(screen.getByRole("menuitem", { name: "Add to playground" }).getAttribute("aria-disabled")).toBe("true");
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  store.dispatch({ type: "placement-added", placement: { ...TRACK_DEFAULTS, id: "other", asset: walker.id, xM: 10, zM: 0, yawDeg: 0, pick: null, offsetS: 0, mirrored: false } });
  finish({ asset: walker });
  await waitFor(() => expect(store.getSnapshot().playground.placements).toHaveLength(2));
  expect(store.getSnapshot().playground.placements[1]!.xM).toBeGreaterThan(10);
  expect(asset).toHaveBeenCalledTimes(1);
});

it("does not add an asset after the catalog row unmounts", async () => {
  let finish!: (value: { asset: Asset } | null) => void;
  const { store } = await setup(() => new Promise((resolve) => { finish = resolve; }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Add to playground" }));
  await screen.findByRole("progressbar");
  cleanup();
  finish({ asset: walker });
  await waitFor(() => expect(store.getSnapshot().playground.placements).toHaveLength(0));
});
