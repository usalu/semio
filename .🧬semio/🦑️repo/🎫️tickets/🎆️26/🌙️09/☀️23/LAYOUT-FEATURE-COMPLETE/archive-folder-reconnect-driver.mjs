import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const path = process.argv[2];
const witness = pathToFileURL(process.argv[3]).href;
Bun.plugin({ name: "Archive folder reconnect witness", setup(builder) {
  builder.onLoad({filter: /browser-react-journey\.mjs$/}, async ({path}) => {
    const source = await readFile(path, "utf8");
    const target = "  page = await context.newPage();";
    assert.equal(source.split(target).length, 2);
    return {contents: source.replace(target, target + "\n  await (await import(" + JSON.stringify(witness) + ")).installFolderReattachWitness(page);"), loader: "js"};
  });
}});
await import(pathToFileURL(path).href);
