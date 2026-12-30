import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { plugin } from "bun";

const overlay = process.env.JACK_PUBLICATION_OVERLAY;
assert(overlay && isAbsolute(overlay));
const ticket = import.meta.dirname;
const root = resolve(ticket, "../../../../../../..");
const inputs = [join(ticket, "🗑️generated", "mf", "tree"), join(ticket, "🗑️generated", "me", "tree"), root];
const scopes = new Set(["🧰️framework", "✏️s", "🏢️semio-tech"]);

plugin({name:"Jack publication held overlay", setup(build) {
  build.onResolve({filter:/^(?:\.{1,2}[\\/]|\/|[A-Za-z]:[\\/])/u}, ({path, importer}) => {
    const target = isAbsolute(path) ? path : resolve(dirname(importer), path);
    for (const input of inputs) {
      const suffix = relative(input, target);
      if (!scopes.has(suffix.split(sep)[0]!)) continue;
      const file = join(overlay, suffix);
      return existsSync(file) ? {path:file} : undefined;
    }
  });
}});
