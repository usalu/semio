import { expect, test } from "bun:test";
import { join, parse } from "node:path";
import { localSiteCatalogRootV1 } from "../🟦️.ts";
import cases from "./🧫️cases.json" with { type: "json" };

const products = join(parse(process.cwd()).root, "products");
const session = join(products, "browser", "release", "static-sites", "remodel", "session");
const catalogs = {
  session,
  other: join(products, "browser", "release", "static-sites", "draw", "session"),
  relative: join("browser", "release", "static-sites", "remodel", "session"),
};

for (const fixture of cases) {
  test(fixture.name, () => {
    const catalog = catalogs[fixture.catalog as keyof typeof catalogs];
    const select = () => localSiteCatalogRootV1(products, fixture.variant ?? "remodel", fixture.renderer ?? "react", fixture.profile ?? "release", catalog, fixture.hub);
    if (fixture.accepted) expect(select()).toBe(session);
    else expect(select).toThrow();
  });
}
