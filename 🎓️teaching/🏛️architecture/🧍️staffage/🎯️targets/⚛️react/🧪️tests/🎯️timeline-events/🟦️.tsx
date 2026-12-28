/** 🎯️ The lane layout retains every event and prevents intersecting targets. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Asset } from "@teaching/staffage";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { CatalogStore } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { ClipTimeline, eventLanes } from "../../🔨️modules/🔬️detail/🎞️clips/🟦️.tsx";

describe("timeline event lanes", () => {
  it.each([[320, 44], [760, 44], [1200, 24]])("keeps coincident and nearby events separate at %i px", (width, marker) => {
    const times = [0, 0.15, 0.15, 0.17, 0.4, 0.9, 1, 0.61];
    const lanes = eventLanes(times, 1, width, marker);
    expect(lanes).toHaveLength(times.length);
    for (let a = 0; a < times.length; a++) for (let b = a + 1; b < times.length; b++) {
      if (lanes[a] === lanes[b]) expect(Math.abs(times[a]! - times[b]!) * width).toBeGreaterThanOrEqual(marker);
    }
  });
  it("keeps clamped endpoint events separated and retains all identities", () => {
    const times = [-1, 0, 0, 1, 1, 2];
    const lanes = eventLanes(times, 1, 200, 44);
    expect(new Set(lanes.slice(0, 3)).size).toBe(3);
    expect(new Set(lanes.slice(3)).size).toBe(3);
    expect(eventLanes([], 1, 200, 44)).toEqual([]);
  });
  it("reflows safely when the track narrows or marker grows", () => {
    const times = [0.1, 0.2, 0.3];
    expect(new Set(eventLanes(times, 1, 1000, 44)).size).toBe(1);
    expect(new Set(eventLanes(times, 1, 200, 44)).size).toBeGreaterThan(1);
    expect(new Set(eventLanes(times, 1, 1000, 150)).size).toBeGreaterThan(1);
  });
});


afterEach(cleanup);
it("preserves both coincident identities and exact seek callbacks", () => {
  const asset = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/👤️humans/walking-commuter/🔣️.json"), "utf8")) as { asset: Asset }).asset;
  const clip = asset.clips.find((item) => item.id === "walk-cycle")!, onSeek = vi.fn();
  const catalog = new CatalogStore({ manifest: async () => { throw new Error("unused"); }, category: async () => null });
  render(<ArchiveProvider language="en" t={translator("en")} catalog={catalog} store={new ArchiveStore(memoryStorage(), ["dark-line"])}><ClipTimeline asset={asset} clip={clip} timeS={0} onSeek={onSeek} /></ArchiveProvider>);
  for (const name of ["Right toe-off, contact off, 0.150 s", "Left foot flat, contact on, 0.150 s"]) {
    const marker = screen.getByRole("button", { name });
    marker.focus(); fireEvent.click(marker);
    expect(onSeek).toHaveBeenLastCalledWith(0.15);
    expect(document.activeElement).toBe(marker);
  }
  expect(onSeek).toHaveBeenCalledTimes(2);
});
