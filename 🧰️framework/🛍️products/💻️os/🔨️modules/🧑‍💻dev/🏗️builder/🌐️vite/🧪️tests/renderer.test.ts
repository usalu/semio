import { describe, expect, it } from "bun:test";
import { createRequire } from "node:module";
import { basename, resolve } from "node:path";
import fixture from "./renderer.json" with { type: "json" };
import schema from "./renderer.schema.json" with { type: "json" };
import { activeRendererPathV1 } from "../🖥️renderer.ts";

const Ajv = createRequire(import.meta.url)("ajv").default;

describe("selected renderer", () => {
  it("routes each declared choice to its own entry", () => {
    expect(new Ajv().validate(schema, fixture)).toBe(true);
    for (const row of fixture.cases) expect(activeRendererPathV1("workspace", row.renderer)).toBe(resolve("workspace", "🖥️renderer", row.entry));
    expect(basename(activeRendererPathV1("/workspace", "react"))).not.toBe(basename(activeRendererPathV1("/workspace", "wgpu")));
  });
  it("keeps renderer imports separate and forwards product ports", async () => {
    const root = new URL("../../../🖥️renderer/", import.meta.url);
    const react = await Bun.file(new URL("⚛️react.ts", root)).text();
    const wgpu = await Bun.file(new URL("🧊️wgpu.ts", root)).text();
    expect(react).toContain('@semio-tech/framework-renderer-react');
    expect(react).not.toContain('@semio-tech/framework-renderer-wgpu');
    expect(wgpu).toContain('@semio-tech/framework-renderer-wgpu');
    expect(wgpu).not.toContain('@semio-tech/framework-renderer-react');
    for (const name of ["siteNavigation", "formatCatalog: options.formatCatalog", "samples: options.samples"]) expect(react).toContain(name);
    expect(wgpu).toContain('pageBindings: true');
  });
});
