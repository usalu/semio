import { expect, test } from "bun:test";
import { join } from "node:path";
import Ajv from "ajv";
import * as publication from "../📤️publication/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

test("site declaration and every linked file can be observed through the shared validator", async () => {
  expect(new Ajv({ strict: false }).compile(schema)(fixture.site)).toBe(true);
  const seen: string[] = [];
  const root = join(import.meta.dir, "virtual");
  const files = new Set(fixture.pictures.map(name => join(root, name)));
  const stat = async (path: string) => {
    seen.push(path);
    if (!files.has(path)) throw Object.assign(new Error("missing"), { code: "ENOENT" });
    return { isSymbolicLink: () => false, isFile: () => true, isDirectory: () => false };
  };
  await publication.validateSiteDeclarationV1({ site: fixture.site, siteRoot: root, stat });
  expect(seen).toEqual(fixture.pictures.map(name => join(root, name)));
  const duplicate = { ...fixture.site, editors: [fixture.site.editors[0]!, fixture.site.editors[0]!] };
  await expect(publication.validateSiteDeclarationV1({ site: duplicate, siteRoot: root, stat })).rejects.toThrow("A site declares each editor once");
  const invalid = { ...fixture.site, title: { en: "Only one language" } };
  expect(new Ajv({ strict: false }).compile(schema)(invalid)).toBe(false);
  await expect(publication.validateSiteDeclarationV1({ site: invalid as typeof fixture.site, siteRoot: root, stat })).rejects.toThrow("Invalid site declaration");
  const escaped = { ...fixture.site, icon: "../outside.svg" };
  await expect(publication.validateSiteDeclarationV1({ site: escaped, siteRoot: root, stat })).rejects.toThrow();
  const symlink = async () => ({ isSymbolicLink: () => true, isFile: () => true, isDirectory: () => false });
  await expect(publication.validateSiteDeclarationV1({ site: fixture.site, siteRoot: root, stat: symlink })).rejects.toThrow("Destination holds something else");
  const controller = new AbortController(); controller.abort();
  await expect(publication.validateSiteDeclarationV1({ site: fixture.site, siteRoot: root, stat, signal: controller.signal })).rejects.toThrow();
  files.delete(join(root, "beta.svg"));
  await expect(publication.validateSiteDeclarationV1({ site: fixture.site, siteRoot: root, stat })).rejects.toThrow("Missing site picture: beta.svg");
});
