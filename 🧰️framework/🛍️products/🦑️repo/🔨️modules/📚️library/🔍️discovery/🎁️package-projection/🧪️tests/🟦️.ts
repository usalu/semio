import {expect, test} from "bun:test";
import Ajv from "ajv";
import workspaceImportSchema from "../🧬️schema/📦️workspace-import/🔣️.json" with {type:"json"};
import {parseSemanticPackageBrowserProfile} from "../🟦️.ts";
import {loadCatalogTaxonomy} from "../../🔐️taxonomy-authority/🟦️.ts";

test("package projection can initialize before registry taxonomy validation", () => {
  const taxonomy = loadCatalogTaxonomy();
  const profile = taxonomy.generatorContracts["wgpu-frame-worker"]!.packageGeneration!.browserProfile;
  expect(parseSemanticPackageBrowserProfile(profile, taxonomy.pathEmojiPolicy.genericEmojiIdentities)).toEqual(profile);
  const validate = new Ajv({strict:false}).compile(workspaceImportSchema);
  expect(Object.keys(profile.workspaceImports).every(key => validate(key))).toBe(true);
  expect(validate("invalid specifier")).toBe(false);
  const invalid = {...profile, workspaceImports: {...profile.workspaceImports, ["invalid specifier"]: Object.values(profile.workspaceImports)[0]}};
  expect(() => parseSemanticPackageBrowserProfile(invalid, taxonomy.pathEmojiPolicy.genericEmojiIdentities)).toThrow();
});
