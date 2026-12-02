import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { derivedViewerPathV1, parsePlaygroundsForCrate } from "../../🎮️playground/🔎️discovery/🟦️.ts";
import type { PlaygroundEntry } from "../../🎮️playground/📋️contract/🟦️.ts";

const repoRoot = findWorkspaceRoot();
const generated = JSON.parse(readFileSync(join(repoRoot, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json"), "utf8")) as readonly PlaygroundEntry[];

/** 👁️ Every playground variant whose composition registers a viewer for its artifact must publish the viewer role path. */
describe("viewer role catalog entries", () => {
  it("derives the viewer path for gismap and gisterrain from the composition source", () => {
    const rows = parsePlaygroundsForCrate(join(repoRoot, "🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust/Cargo.toml"), "gis", "🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust", repoRoot);
    expect(rows.map((row) => [row.variant, row.app, row.viewerPath])).toEqual([
      ["gis2d", "s.gis.gismap@1/*#editor", "/?plugin=gis2d&role=viewer"],
      ["verfolgen", "s.gis.gismap@1/*#editor", "/?plugin=verfolgen&role=viewer"],
      ["gis3d", "s.gis.gisterrain@1/*#editor", "/?plugin=gis3d&role=viewer"],
    ]);
  });

  it("derives only registered viewers from language-neutral cases", () => {
    const fixture = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8")) as { cases: { name: string; source: string; viewer: boolean }[] };
    const oracle = new Ajv().compile({ type: "string", anyOf: [
      { pattern: "\\.registered::<semio_hub_gis_gismap_viewer_registration::[A-Za-z0-9_]+>" },
      { pattern: "\\.viewer::<semio_s_artifact_gis_gismap[:_]" },
    ] });
    for (const row of fixture.cases) {
      const view = { kind: () => "file" as const, readText: () => row.source, entries: () => [], readBytes: () => new Uint8Array() };
      const entry = { variant: "gis2d", app: "s.gis.gismap@1/*#editor", cratePath: "a/b/c/d" } as PlaygroundEntry;
      expect(oracle(row.source), row.name).toBe(row.viewer);
      expect(derivedViewerPathV1(entry, repoRoot, view), row.name).toBe(row.viewer ? "/?plugin=gis2d&role=viewer" : undefined);
    }
  });

  it("keeps an explicit viewer_path over the derived one", () => {
    const rows = parsePlaygroundsForCrate(join(repoRoot, "🌎️hub/🧩️compositions/🌀️procedural/🧩️component/📦️packages/🦀️rust/Cargo.toml"), "procedural", "🌎️hub/🧩️compositions/🌀️procedural/🧩️component/📦️packages/🦀️rust", repoRoot);
    expect(rows.find((row) => row.variant === "generation3d")?.viewerPath).toBe("/?plugin=generation3d&role=viewer");
  });

  it("publishes a viewer path for every generated playground row whose composition registers a viewer", () => {
    const missing = generated.filter((row) => derivedViewerPathV1(row, repoRoot) !== undefined && row.viewerPath === undefined).map((row) => row.variant);
    expect(missing).toEqual([]);
  });

  it("leaves rows without a registered viewer unpublished", () => {
    expect(derivedViewerPathV1({ variant: "none", app: "s.none.none@1/*#editor", cratePath: "🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust" } as PlaygroundEntry, repoRoot)).toBeUndefined();
  });
});
