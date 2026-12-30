/** 🧮 Verifies the neutral component vectors with the Jco parser and printer. */
import { expect, test } from "bun:test";
import { parse, print } from "@bytecodealliance/jco";
import fixtures from "./wfc-wasm-component-size-fixture.json";

for (const fixture of fixtures) {
  test(fixture.name, async () => {
    const bytes = Buffer.from(fixture.hex, "hex");
    if (fixture.error) {
      await expect(print(bytes)).rejects.toThrow();
      return;
    }
    const source = await print(bytes);
    const cores = fixture.cores ?? [];
    expect((source.match(/\(core module /gu) ?? []).length).toBe(cores.length);
    expect((source.match(/\(func /gu) ?? []).length).toBe(cores.reduce((total, core) => total + core.functions, 0));
    expect(Buffer.from(await parse(source)).toString("hex")).toBe(fixture.hex);
  });
}
