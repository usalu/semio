import * as ModuleUnderTest from "../../🟦️.ts";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
type TestSource = { readonly directory: string; readonly url: string };

export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: Pick<typeof import("../../🟦️.ts"), "parseMediaTransportProps" | "renderMedia">, source: TestSource): Promise<void> {
  const { parseMediaTransportProps, renderMedia } = dependencies;
  const { describe, expect, it } = vitest;
  const view = {
    durationMs: 60_000,
    positionMs: 61_000,
    selectionStartMs: 1_000,
    selectionEndMs: 70_000,
    kind: "video" as const,
    mediaType: "video/mp4",
    revision: "9007199254740993",
    locale: "de" as const,
    resource: { kind: "artifact-media-export" as const, controllerId: "stdio.mp4.editor", appInstanceId: 23, parentDocumentId: "document-mp4-1", outputPort: "playback:out" as const, revision: "9007199254740993", generation: "9007199254740995", variant: 0 },
    capability: { status: "loading" as const, reason: null },
    hostContentHeight: 360, trim: null,
  };

  describe("media transport contract", () => {
    it("projects localized bounded timing into the reserved host extension", () => {
      const node = renderMedia(view);
      if (node.component.type !== "extension") throw new Error("expected extension");
      expect(node.component.extension).toBe("framework.media.transport@1");
      expect(node.component.props).toMatchObject({ durationMs: 60_000, positionMs: 60_000, selectionStartMs: 1_000, selectionEndMs: 60_000, locale: "de", labels: { play: "Wiedergabe", cancel: "Abbrechen" } });
    });

    it("keeps unknown duration honest and rejects lossy revisions or foreign fields", () => {
      const node = renderMedia({ ...view, durationMs: null, positionMs: 25, selectionStartMs: 1, selectionEndMs: 2 });
      if (node.component.type !== "extension") throw new Error("expected extension");
      const props = parseMediaTransportProps(node.component.props);
      expect(props).toMatchObject({ durationMs: null, positionMs: 0, selectionStartMs: null, selectionEndMs: null });
      expect(() => parseMediaTransportProps({ ...props, revision: "18446744073709551616" })).toThrow("media-transport.identity");
      expect(() => parseMediaTransportProps({ ...props, unexpected: true })).toThrow("media-transport.props");
    });

    it("matches the language-agnostic JSON Schema through Ajv", async () => {
      const { readFile } = await import("node:fs/promises");
      const { default: Ajv2020 } = await import("ajv/dist/2020");
      const schema = JSON.parse(await readFile(new URL("./🧬️contract/🔣️.json", source.url), "utf8"));
      const node = renderMedia(view);
      if (node.component.type !== "extension") throw new Error("expected extension");
      const validate = new Ajv2020({ strict: true }).compile(schema);
      expect(validate(node.component.props), JSON.stringify(validate.errors)).toBe(true);
      const labels = JSON.parse(await readFile(new URL("./🧬️contract/keep-label.fixture.json", source.url), "utf8"));
      for (const { value, valid } of labels.cases) {
        const candidate = { ...node.component.props, keepArtifact: value };
        expect(validate(candidate)).toBe(valid);
        if (valid) expect(parseMediaTransportProps(candidate).keepArtifact).toBe(value);
        else expect(() => parseMediaTransportProps(candidate)).toThrow();
      }
      for (const value of ["a".repeat(128), "a".repeat(129)]) {
        const candidate = { ...node.component.props, keepArtifact: value };
        expect(validate(candidate)).toBe(value.length === 128);
        if (value.length === 128) expect(parseMediaTransportProps(candidate).keepArtifact).toBe(value);
        else expect(() => parseMediaTransportProps(candidate)).toThrow();
      }
      for (const variant of [-1, 0.5, 4_294_967_296, "0"]) {
        const props = { ...node.component.props, resource: { ...view.resource, variant } };
        expect(validate(props)).toBe(false);
        expect(() => parseMediaTransportProps(props)).toThrow();
      }
      const props = { ...node.component.props, resource: { ...view.resource, variant: 4_294_967_295 } };
      expect(validate(props)).toBe(true);
      expect(parseMediaTransportProps(props).resource?.variant).toBe(4_294_967_295);
    });
  });
}

const moduleUnderTestUrl = pathToFileURL(resolve(import.meta.dirname, "../../🟦️.ts")).href;
const moduleUnderTestDirectory = resolve(import.meta.dirname, "../..");
const vitestApi = await import("vitest");
await registerTests1(vitestApi, { parseMediaTransportProps: ModuleUnderTest.parseMediaTransportProps, renderMedia: ModuleUnderTest.renderMedia }, { directory: moduleUnderTestDirectory, url: moduleUnderTestUrl });
