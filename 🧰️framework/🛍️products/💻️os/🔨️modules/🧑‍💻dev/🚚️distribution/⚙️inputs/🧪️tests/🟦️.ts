import { expect, test } from "bun:test";
import { productionBrowserInputHash } from "../🟦️.ts";
import fixture from "./🔣️.json";

for (const { name, variables, environment } of fixture.cases) {
  test(`browser input hash identifies the ${name}`, async () => {
    const files = fixture.files.map((file) => [file, null]);
    const expected = new Bun.CryptoHasher("sha256").update(JSON.stringify({ environment, files })).digest("hex");
    expect(await productionBrowserInputHash(import.meta.dir, variables)).toBe(expected);
  });
}
