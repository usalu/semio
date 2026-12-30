import * as React from "react";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { ShellSampleOfferV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎁️sample-hand-over/🟦️.tsx";
import { fileChooserAllowedV1, requestFileSelectionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎁️sample-offer/🧫️fixtures/🔣️.json";

vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts", () => ({ programHistoryKeyV1: () => "owner", programHistoryProjectionV1: () => ({ canUndo: false }) }));
afterEach(() => { cleanup(); vi.unstubAllGlobals(); vi.restoreAllMocks(); });

for (const locale of ["en", "de"] as const) for (const failure of ["throw", "refuse"] as const) it(`withdraws an unconsumed sample after dispatch ${failure} (${locale})`, async () => {
  vi.spyOn(console, "warn").mockImplementation(() => {});
  vi.stubGlobal("navigator", { userActivation: { isActive: false } });
  vi.stubGlobal("fetch", async (path: string) => new Response(new Uint8Array(path === "a.jpg" ? 3 : 5)));
  const sample = fixture.valid.samples[0]!;
  render(<ShellSampleOfferV1 port={{ manifest: fixture.valid, url: path => path }} session={{} as never} locale={locale} controllerId="raster" historyStore={{ subscribe: () => () => {}, get: () => ({}) } as never} measures={{}} onAction={async () => { if (failure === "throw") throw Error("dispatch failed"); return { kind: "refused", reason: "fixture" } as never; }} />);
  fireEvent.click(screen.getByRole("button", { name: new RegExp(sample.title[locale]) }));
  await waitFor(() => expect(screen.getByRole("alert")).toBeTruthy());
  expect(fileChooserAllowedV1()).toBe(false);
  const clicked = vi.spyOn(HTMLInputElement.prototype, "click").mockImplementation(function () { this.dispatchEvent(new Event("cancel")); });
  await expect(requestFileSelectionV1("image/*", true)).resolves.toEqual([]);
  expect(clicked).toHaveBeenCalledOnce();
});
