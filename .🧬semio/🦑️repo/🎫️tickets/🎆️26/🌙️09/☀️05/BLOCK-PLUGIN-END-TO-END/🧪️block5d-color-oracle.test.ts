import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import colorString from "color-string";
import convert from "color-convert";
import { Color } from "three";

const hex = (rgb: number[], alpha?: number) => "#" + [...rgb, ...(alpha === undefined ? [] : [Math.round(alpha * 255)])].map(value => value.toString(16).padStart(2, "0")).join("");
test("CSS library and actual Three material colors match neutral vectors", async () => {
  const rows = (await readFile(new URL("./🧫️block5d-colors.tsv", import.meta.url), "utf8")).trim().split("\n");
  for (const row of rows) {
    const [input, plan, world] = row.split("\t");
    const parsed = colorString.get(input!);
    const rgb = parsed?.model === "hsl" ? convert.hsl.rgb(...parsed.value.slice(0, 3)) : parsed?.model === "rgb" ? parsed.value.slice(0, 3) : undefined;
    const alpha = parsed?.value[3] ?? 1;
    expect(rgb ? hex(rgb, alpha < 1 ? alpha : undefined) : "#e69e36").toBe(plan);
    expect(rgb ? hex(rgb) : "#888888").toBe(world);
    expect(new Color(world!).getHexString()).toBe(world!.slice(1));
  }
  expect(new Color("hsl(206 52% 48%)").getHexString()).toBe("ffffff");
});
