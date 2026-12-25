/** 🏷️ One deployment of the static site never mixes with another: every folder the pages load from carries the hash of its content, so a path has one content for ever.
 * The stable entries (pages, store worker, `release.json`) are all that change in place. */
import { createHash } from "node:crypto";

export const TREES = ["🔌️plugin-modules", "renderer-modules", "🖼️assets"], BUNDLES = "🧶️bundles";
/** 🪪️ Files of at least this size are kept by content, so that an unchanged one survives a new deployment. */
export const LARGE = 100_000;
export const digest = bytes => createHash("sha256").update(bytes).digest("hex").slice(0, 16);
const textual = name => /\.(?:js|mjs|css|html)$/u.test(name);
const escaped = text => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
/** 🔗️ A folder name is a reference only where a string or an address starts with it, never inside a source path. */
/** 🔣️ The bundler also writes an address percent-encoded (workers, engines, stylesheet fonts). */
const spelled = renamed => Object.entries(renamed).flatMap(([from, to]) => [...new Set([from, encodeURI(from)])].map(form => [form, form === from ? to : encodeURI(to)]));
const rename = (text, renamed) => spelled(renamed).reduce((now, [from, to]) => now.replace(new RegExp(`(?<=["'\`(=]\\.?/|\\[["']|,["'])${escaped(from)}(?=[/"'\`)])`, "gu"), to), text);
const under = (files, tree) => [...files.keys()].filter(name => name.startsWith(`${tree}/`)).sort();
const hashOf = (files, tree) => digest(under(files, tree).map(name => `${name}\0${digest(files.get(name))}`).join("\n"));
const rewrite = (files, names, renamed) => { for (const name of names) if (textual(name)) files.set(name, Buffer.from(rename(files.get(name).toString("utf8"), renamed))); };
const move = (files, renamed) => new Map([...files].map(([name, bytes]) => { const [first, ...rest] = name.split("/"); return [rest.length && renamed[first] ? [renamed[first], ...rest].join("/") : name, bytes]; }));

/** 📦️ `files` maps site paths to bytes. Returns the renamed files, the hashed folders and the digests of the large files in them. */
export function release(source) {
  let files = new Map([...source].map(([name, bytes]) => [name, Buffer.from(bytes)]));
  const leaves = Object.fromEntries(TREES.filter(tree => under(files, tree).length).map(tree => [tree, `${tree}.${hashOf(files, tree)}`]));
  const pages = [...files.keys()].filter(name => !name.includes("/") && name.endsWith(".html"));
  rewrite(files, [...under(files, BUNDLES), ...pages], leaves);
  /* The bundles name themselves, so their hash is taken over the files as they will be served, the own hash written as zeros. */
  const blank = `${BUNDLES}.${"0".repeat(16)}`, bundles = {};
  if (under(files, BUNDLES).length) {
    rewrite(files, [...under(files, BUNDLES), ...pages], { [BUNDLES]: blank });
    bundles[BUNDLES] = `${BUNDLES}.${hashOf(files, BUNDLES)}`;
    for (const name of [...under(files, BUNDLES), ...pages]) if (textual(name)) files.set(name, Buffer.from(spelled({ [blank]: bundles[BUNDLES] }).reduce((text, [from, to]) => text.replaceAll(from, to), files.get(name).toString("utf8"))));
  }
  const renamed = { ...leaves, ...bundles };
  const left = Object.keys(renamed).flatMap(tree => [...new Set([tree, encodeURI(tree)])]).map(escaped);
  const unnamed = new RegExp(`["'\x60(=]\\.?/(?:${left.join("|")})/[^"'\x60)]{0,80}`, "u");
  for (const name of [...under(files, BUNDLES), ...pages]) { const found = textual(name) && unnamed.exec(files.get(name).toString("utf8")); if (found) throw new Error(`${name} still names a folder without its hash: ${found[0]}`); }
  files = move(files, renamed);
  const trees = Object.values(renamed).map(tree => `/${tree}/`);
  const large = Object.fromEntries([...files].filter(([name, bytes]) => bytes.length >= LARGE && trees.some(tree => `/${name}`.startsWith(tree))).map(([name, bytes]) => [`/${name}`, digest(bytes)]));
  return { files, trees, large };
}

/** 🧾️ What the store worker may answer from the browser's cache: this deployment and the one before it, whose pages may still be open. */
export const kept = (now, before) => ({ trees: [...new Set([...now.trees, ...(before?.trees ?? [])])], large: { ...before?.large, ...now.large } });

/** 🚦️ The files a first visit needs, in the order of `patterns`; `*` stands for one path segment or part of one, `**` for any depth. */
export function startup(files, patterns, wire) {
  const matches = pattern => new RegExp(`^${pattern.split("**").map(part => part.split("*").map(escaped).join("[^/]*")).join(".*")}$`, "u");
  return patterns.flatMap(pattern => [...files.keys()].filter(name => matches(pattern).test(name)).sort()).filter((name, index, all) => all.indexOf(name) === index).map(name => ({ path: `/${name}`, size: files.get(name).length, wire: wire(files.get(name), name) }));
}
