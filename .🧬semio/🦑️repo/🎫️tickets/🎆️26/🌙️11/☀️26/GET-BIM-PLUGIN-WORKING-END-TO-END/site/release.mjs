/** 🏷️ One deployment of the static site never mixes with another: every folder the pages load from carries the hash of its content, so a path has one content for ever.
 * The stable entries (pages, store worker, `release.json`) are all that change in place. */
import { createHash } from "node:crypto";

export const TREES = ["🔌️plugin-modules", "renderer-modules", "🖼️assets"], BUNDLES = "🧶️bundles";
/** 🪪️ Files of at least this size are kept by content, so that an unchanged one survives a new deployment. */
export const LARGE = 100_000;
export const digest = bytes => createHash("sha256").update(bytes).digest("hex").slice(0, 16);
export const assetDigest = bytes => createHash("sha256").update(bytes).digest("hex");
/** 🧰 Copies external buffers or reuses privately owned package inputs. */
function releaseFiles(source, reuseBuffers) {
  const files = new Map();
  for (const [name, bytes] of source) {
    files.set(name, reuseBuffers && Buffer.isBuffer(bytes) ? bytes : Buffer.from(bytes));
  }
  return files;
}
const textual = name => /\.(?:js|mjs|css|html)$/u.test(name);
const escaped = text => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
/** 🔗️ A folder name is a reference only where a string or an address starts with it, never inside a source path. */
/** 🔣️ The bundler also writes an address percent-encoded (workers, engines, stylesheet fonts). */
const spelled = renamed => Object.entries(renamed).flatMap(([from, to]) => [...new Set([from, encodeURI(from)])].map(form => [form, form === from ? to : encodeURI(to)]));
const rename = (text, renamed) => spelled(renamed).reduce((now, [from, to]) => now.replace(new RegExp(`(?<=["'\`(=]\\.?/|\\[["']|,["'])${escaped(from)}(?=[/"'\`)])`, "gu"), to), text);
const under = (files, tree) => [...files.keys()].filter(name => name.startsWith(`${tree}/`)).sort();
const hashOf = (files, tree) => digest(under(files, tree).map(name => `${name}\0${digest(files.get(name))}`).join("\n"));
const rewriteText = (files, names, transform) => {
  for (const name of names) {
    if (!textual(name)) continue;
    const before = files.get(name).toString("utf8"), after = transform(before);
    if (after !== before) files.set(name, Buffer.from(after));
  }
};
const rewrite = (files, names, renamed) => rewriteText(files, names, text => rename(text, renamed));
const move = (files, renamed) => new Map([...files].map(([name, bytes]) => { const [first, ...rest] = name.split("/"); return [rest.length && renamed[first] ? [renamed[first], ...rest].join("/") : name, bytes]; }));

const VITE_PRELOAD = "__SEMIO_VITE_PRELOAD_ASSETS__";

/** 🧭️ Translates the pinned Vite asset layout without changing relative chunk imports. */
export function normalizeVite(source, { reuseBuffers = false } = {}) {
  const files = releaseFiles(source, reuseBuffers);
  const assets = [...files.keys()].filter(name => name.startsWith("assets/"));
  if (!assets.length) return files;
  if ([...files.keys()].some(name => name.startsWith(BUNDLES + "/"))) throw new Error("Both Vite and historical bundle folders are present");
  const known = new Set(assets);
  for (const [name, bytes] of files) {
    if (!textual(name)) continue;
    let body = bytes.toString("utf8"); const original = body;
    if (body.includes(VITE_PRELOAD)) throw new Error("Reserved Vite normalization marker present");
    body = body.replace(/(__vite__mapDeps\s*=\s*\([^;\n]*?m\.f\s*=\s*\[)([^\]]*)(\])/gu, (_match, before, entries, after) => before + entries.replace(/(["'])assets\/([^"']+)\1/gu, (_entry, quote, path) => {
      if (!known.has("assets/" + path)) throw new Error("Unrecognized Vite preload asset " + path);
      return quote + VITE_PRELOAD + "/" + path + quote;
    }) + after);
    body = body.replace(/(?<=["'\x60(=])(\.?)\/assets\/([^"'\x60\s),?#]*)/gu, (_match, dot, name) => {
      let decoded; try { decoded = decodeURIComponent(name); } catch { throw new Error("Invalid Vite asset URL " + name); }
      if (!decoded || !known.has("assets/" + decoded)) throw new Error("Unrecognized Vite asset URL " + name);
      return dot + "/" + BUNDLES + "/" + name;
    });
    if (/(?:["'\x60(=])(?:\.\.?\/)*assets\//u.test(body)) throw new Error("Unrecognized Vite bare asset reference in " + name);
    if (body !== original && !name.startsWith("assets/") && (name.includes("/") || !name.endsWith(".html"))) throw new Error("Unrecognized Vite reference outside application bundle " + name);
    if (body !== original) files.set(name, Buffer.from(body));
  }
  for (const name of assets) { files.set(BUNDLES + "/" + name.slice("assets/".length), files.get(name)); files.delete(name); }
  return files;
}

/** 📦️ `files` maps site paths to bytes. Returns the renamed files, the hashed folders and the digests of the large files in them. */
export function release(source, { reuseBuffers = false } = {}) {
  let files = releaseFiles(source, reuseBuffers);
  const leaves = Object.fromEntries(TREES.filter(tree => under(files, tree).length).map(tree => [tree, `${tree}.${hashOf(files, tree)}`]));
  const pages = [...files.keys()].filter(name => !name.includes("/") && name.endsWith(".html"));
  rewrite(files, [...under(files, BUNDLES), ...pages], leaves);
  /* The bundles name themselves, so their hash is taken over the files as they will be served, the own hash written as zeros. */
  const blank = `${BUNDLES}.${"0".repeat(16)}`, bundles = {};
  if (under(files, BUNDLES).length) {
    rewrite(files, [...under(files, BUNDLES), ...pages], { [BUNDLES]: blank });
    rewriteText(files, [...under(files, BUNDLES), ...pages], text => text.replaceAll(VITE_PRELOAD, blank));
    bundles[BUNDLES] = `${BUNDLES}.${hashOf(files, BUNDLES)}`;
    const names = spelled({ [blank]: bundles[BUNDLES] });
    rewriteText(files, [...under(files, BUNDLES), ...pages], text => names.reduce((body, [from, to]) => body.replaceAll(from, to), text));
  }
  const renamed = { ...leaves, ...bundles };
  const left = Object.keys(renamed).flatMap(tree => [...new Set([tree, encodeURI(tree)])]).map(escaped);
  const unnamed = new RegExp(`["'\x60(=]\\.?/(?:${left.join("|")})/[^"'\x60)]{0,80}`, "u");
  for (const name of [...under(files, BUNDLES), ...pages]) { const found = textual(name) && unnamed.exec(files.get(name).toString("utf8")); if (found) throw new Error(`${name} still names a folder without its hash: ${found[0]}`); }
  files = move(files, renamed);
  const trees = Object.values(renamed).map(tree => `/${tree}/`);
  const large = Object.fromEntries([...files].filter(([name, bytes]) => bytes.length >= LARGE && trees.some(tree => `/${name}`.startsWith(tree))).map(([name, bytes]) => [`/${name}`, assetDigest(bytes)]));
  return { files, trees, large };
}

/** 🔐️ Verifies the pinned immutable-asset catalogue before authorizing an earlier deployment in the worker. */
export function readPinnedReleaseV1(bytes, pin, historical = false) {
  if (!/^[a-f0-9]{64}$/u.test(pin) || createHash("sha256").update(bytes).digest("hex") !== pin) throw Error("Pages release digest differs from its pin");
  const release = JSON.parse(typeof bytes === "string" ? bytes : new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  const tree = new RegExp(`^/(?:${[...TREES, BUNDLES].map(escaped).join("|")})\\.[a-f0-9]{16}/$`, "u");
  if (!Array.isArray(release?.trees) || !release.trees.length || new Set(release.trees).size !== release.trees.length || !release.trees.every(path => typeof path === "string" && tree.test(path))) throw Error("Invalid immutable Pages trees");
  if (!release.large || typeof release.large !== "object" || Array.isArray(release.large)) throw Error("Invalid immutable Pages assets");
  for (const [path, sha256] of Object.entries(release.large)) {
    if (!release.trees.some(tree => path.startsWith(tree)) || !(historical ? /^(?:[a-f0-9]{16}|[a-f0-9]{64})$/u : /^[a-f0-9]{64}$/u).test(sha256) || /[\\:\u0000-\u001f]/u.test(path) || path.slice(1).split("/").some(part => !part || part === "." || part === "..")) throw Error("Invalid immutable Pages asset");
  }
  return release;
}

/** 🧾️ Authorizes this deployment plus verified immutable URLs used by tabs that are still open. */
export function kept(now, ...before) {
  const trees = new Set(now.trees);
  const large = new Map(Object.entries(now.large));
  for (const hash of large.values()) if (!/^[a-f0-9]{64}$/u.test(hash)) throw Error("Release assets require full digests");
  for (const prior of before.filter(Boolean)) {
    for (const tree of prior.trees) trees.add(tree);
    for (const [path, sha256] of Object.entries(prior.large)) {
      if (!/^[a-f0-9]{64}$/u.test(sha256)) throw Error("Previous assets require verified full digests");
      if (large.has(path) && large.get(path) !== sha256) throw Error(`Immutable Pages asset conflicts at ${path}`);
      large.set(path, sha256);
    }
  }
  return { trees: [...trees], large: Object.fromEntries(large) };
}

/** 🚦️ The files a first visit needs, in the order of `patterns`; `*` stands for one path segment or part of one, `**` for any depth. */
export function startup(files, patterns, wire) {
  const matches = pattern => new RegExp(`^${pattern.split("**").map(part => part.split("*").map(escaped).join("[^/]*")).join(".*")}$`, "u");
  return patterns.flatMap(pattern => [...files.keys()].filter(name => matches(pattern).test(name)).sort()).filter((name, index, all) => all.indexOf(name) === index).map(name => ({ path: `/${name}`, size: files.get(name).length, wire: wire(files.get(name), name) }));
}
