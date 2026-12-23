import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

const source = readFileSync(resolve(import.meta.dirname, "🟦️.tsx"), "utf8");

describe("staged action dialog borders", () => {
  it("keeps the action row flush with the dialog edges instead of inset in a padded box", () => {
    expect(source).toContain('fill="glass"');
    expect(source).toContain('p-0 text-foreground "+glassClass');
    expect(source).toMatch(/<dialog[^>]*data-shared-border-edges="top right bottom left"/u);
    expect(source.match(/<dialog [^\n]*className=\{"([^"]+)"/u)?.[1]?.trim().split(" ")).not.toContain("border");
    expect(source).toContain('<SharedBorderRow edges={["top"]} className="w-full">');
    expect(source).not.toMatch(/<SharedBorderRow[^>]*border-t/u);
    expect(source).not.toContain("ml-auto w-fit");
  });
});
