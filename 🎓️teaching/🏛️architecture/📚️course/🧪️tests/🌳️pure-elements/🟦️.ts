import { rollup } from "rollup";
import { describe, expect, it } from "vitest";
import { courseModuleHasSideEffects } from "../../🏗️builder/🌐️vite/🌳️pure-elements/🟦️.ts";

const bundle = async (moduleSideEffects: (id: string) => boolean): Promise<string> => {
  const files: Record<string, string> = {
    "/app/main.js": 'import { used } from "/app/🖱️ui/🧱️elements/Barrel/🟦️.tsx"; console.log(used);',
    "/app/🖱️ui/🧱️elements/Barrel/🟦️.tsx": 'export { used } from "/app/🖱️ui/🧱️elements/Used/🟦️.tsx"; export { unused } from "/app/🖱️ui/🧱️elements/Unused/🟦️.tsx";',
    "/app/🖱️ui/🧱️elements/Used/🟦️.tsx": 'export const used = make("used");',
    "/app/🖱️ui/🧱️elements/Unused/🟦️.tsx": 'export const unused = make("unused");',
  };
  const build = await rollup({
    input: "/app/main.js",
    treeshake: { moduleSideEffects },
    external: [],
    onwarn: () => undefined,
    plugins: [{ name: "memory", resolveId: (id) => (id in files ? id : null), load: (id) => files[id] ?? null }],
  });
  const { output } = await build.generate({ format: "es" });
  return output[0].code;
};

describe("the side-effect policy of the course bundle", () => {
  it("names the UI elements, and only them, as modules to drop when unused", () => {
    expect(courseModuleHasSideEffects("/r/🖱️ui/🧱️elements/🗨️Popover/🟦️.tsx?x")).toBe(false);
    expect(courseModuleHasSideEffects("C:\\r\\🖱️ui\\🧱️elements\\🗨️Popover\\🟦️.tsx")).toBe(false);
    expect(courseModuleHasSideEffects("/r/🖱️ui/🧱️elements/🗨️Popover/📍️placement/🟦️.ts")).toBe(true);
    expect(courseModuleHasSideEffects("/r/🖱️ui/🔨️modules/x/🟦️.tsx")).toBe(true);
    expect(courseModuleHasSideEffects("/r/app/🟦️.tsx")).toBe(true);
  });

  it("makes the bundler drop an unused element and keep the used one, which the default policy does not", async () => {
    const kept = await bundle(() => true);
    expect(kept).toContain('make("unused")');
    const dropped = await bundle(courseModuleHasSideEffects);
    expect(dropped).toContain('make("used")');
    expect(dropped).not.toContain('make("unused")');
  });
});
