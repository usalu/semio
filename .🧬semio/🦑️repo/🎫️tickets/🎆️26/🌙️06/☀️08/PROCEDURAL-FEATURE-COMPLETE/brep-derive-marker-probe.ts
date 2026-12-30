import assert from "node:assert/strict";
import { readlinkSync, lstatSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { deriveWorkspaceRootV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts";

const [, , sourcePath, mirrorPath] = process.argv;
assert(sourcePath && mirrorPath, "Provide the source and closed workspace paths.");
const source = resolve(sourcePath), mirror = resolve(mirrorPath);
const relative = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/🧬️mutations/✂️delete-edge/🦀️.rs";
const original = join(source, relative), mirrored = join(mirror, relative);
assert(lstatSync(original).isFile());
assert.equal(realpathSync(mirrored), original);
for (const name of ["📋️build-owners.json", "📋️project.json"]) {
  const marker = join(mirror, name);
  assert(lstatSync(marker).isSymbolicLink());
  assert.equal(realpathSync(resolve(mirror, readlinkSync(marker))), realpathSync(join(source, name)));
  assert(lstatSync(join(source, name)).isFile());
}
assert.equal(deriveWorkspaceRootV1(original), source);
assert.equal(deriveWorkspaceRootV1(mirrored), undefined);
console.log(JSON.stringify({ originalWorkspaceFound: true, exactMirrorAliasesVerified: true, mirroredWorkspaceFound: false }));
