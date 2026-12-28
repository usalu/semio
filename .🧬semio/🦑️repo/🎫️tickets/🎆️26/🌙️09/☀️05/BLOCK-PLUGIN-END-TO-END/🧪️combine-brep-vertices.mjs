import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { parsePatch, applyPatch, createPatch, createTwoFilesPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const dir = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const original = new Map(), current = new Map();
for (const name of ["arena-fresh-insert.patch", "brep-labels.patch", "brep-vertices.patch"]) {
  for (const patch of parsePatch(readFileSync(join(dir, name), "utf8"))) {
    const path = patch.newFileName === "/dev/null" ? patch.oldFileName : patch.newFileName;
    if (!original.has(path)) {
      const text = existsSync(path) ? readFileSync(path, "utf8") : "";
      if (patch.oldFileName === "/dev/null" && text !== "") throw new Error(`new path exists: ${path}`);
      original.set(path, text); current.set(path, text);
    }
    let next = applyPatch(current.get(path), patch, { fuzzFactor: 0 });
    if (next === false && name === "brep-vertices.patch" && path.endsWith("/🧊️brep/🦀️.rs")) {
      const anchor = '#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
      const prior = current.get(path);
      if (prior.split(anchor).length !== 2) throw new Error("brep entry anchor changed");
      next = prior.replace(anchor, '#[path = "📍️vertices/🦀️.rs"]\nmod bounded_vertices;\n\n' + anchor);
    }
    if (next === false && name === "brep-vertices.patch" && path.endsWith("/🧊️brep/🧪️tests/🦀️.rs")) {
      const variant = applyPatch(original.get(path), patch, { fuzzFactor: 0 });
      if (variant === false || !variant.startsWith(original.get(path))) throw new Error("vertex test is not a pure append");
      next = current.get(path) + variant.slice(original.get(path).length);
    }
    if (next === false) throw new Error(`staged patches conflict at ${path}`);
    current.set(path, next);
  }
}
let merged = "";
for (const [path, before] of original) {
  const after = current.get(path);
  merged += existsSync(path) ? createPatch(path, before, after, "live", "proposed") : createTwoFilesPatch("/dev/null", path, "", after, "live", "proposed");
}
const output = join(dir, "brep-vertex-slice.patch"); writeFileSync(output, merged); console.log(`staged ${output}`);
