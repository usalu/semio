import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { projectWgpuBrowserClosure, type WgpuBrowserAuthority, type WgpuBrowserClosure } from "../🟦️.ts";
import fixture from "./🔣️.json";

test("projects a concurrently declared browser input exactly once", () => {
  const authority: WgpuBrowserAuthority = {
    taxonomy: {
      pathEmojiPolicy: { genericEmojiIdentities: [] },
      generatorContracts: {
        "wgpu-frame-worker": {
          inputPatterns: fixture.formerlyDerived,
          packageGeneration: {
            browserProfile: { ownerPath: "src", inlineTestDefine: "false", entries: [], workspaceImports: {}, sourceModulePaths: fixture.formerlyDerived },
          },
        },
      },
    },
    project: { namedInputs: { browserBootSources: [], frameWorkerSources: fixture.declared } },
  };
  const closure: WgpuBrowserClosure = {
    modules: fixture.observed, entryInputs: { "browser-boot": [], "renderer-boot": [] }, workspaceImports: {},
  };
  const db = new Database(":memory:");
  try {
    const authored = db.query(`SELECT key FROM json_each(?)
      WHERE type != 'text' OR value NOT IN (
        SELECT '{workspaceRoot}/' || value FROM json_each(?) UNION
        SELECT '{workspaceRoot}/' || value FROM json_each(?)
      ) ORDER BY key`).all(JSON.stringify(fixture.declared), JSON.stringify(fixture.formerlyDerived), JSON.stringify(fixture.observed)) as { key: number }[];
    expect([...authored.map(({ key }) => fixture.declared[key]), ...fixture.observed.map(path => "{workspaceRoot}/" + path)]).toEqual(fixture.expected);
  } finally {
    db.close();
  }
  const projected = projectWgpuBrowserClosure(authority, closure);
  expect(projected.project.namedInputs.frameWorkerSources).toEqual(fixture.expected);
  expect(projectWgpuBrowserClosure(projected, closure)).toEqual(projected);
});
