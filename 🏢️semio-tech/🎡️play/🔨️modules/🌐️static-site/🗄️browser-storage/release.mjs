/** 🏷️ One deployment of the static site never mixes with another: every folder the pages load from carries the hash of its content, so a path has one content for ever.
 * The stable entries (pages, store worker, `release.json`) are all that change in place. */
import { createHash } from "node:crypto";

export const PLUGINS = "🔌️plugin-modules", TREES = [PLUGINS, "renderer-modules", "🖼️assets"], BUNDLES = "🧶️bundles";
/** 🪪️ Files of at least this size are kept by content, so that an unchanged one survives a new deployment. */
export const LARGE = 100_000;
export const digest = bytes => createHash("sha256").update(bytes).digest("hex").slice(0, 16);
const textual = name => /\.(?:js|mjs|css|html)$/u.test(name);
const escaped = text => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
/** 🔗️ A folder name is a reference only where a string or an address starts with it, never inside a source path. */
/** 🔣️ The bundler also writes an address percent-encoded (workers, engines, stylesheet fonts). */
const spelled = renamed => Object.entries(renamed).flatMap(([from, to]) => [...new Set([from, encodeURI(from)])].map(form => [form, form === from ? to : encodeURI(to)]));
const rename = (text, renamed) => spelled(renamed).reduce((now, [from, to]) => now.replace(new RegExp(`(?<=["'\`(=]\\.?/|\\[["']|,["'])${escaped(from)}(?=[/"'\`)])`, "gu"), to), text);
const under = (names, tree) => names.filter(name => name.startsWith(`${tree}/`));
const entryHash = (name, identity) => `${name}\0${identity}`;
const treeHash = entries => digest(entries.sort().join("\n"));
const blankBundles = `${BUNDLES}.${"0".repeat(16)}`;
const replaceBundleName = (text, from, to) => spelled({[from]: to}).reduce((value, [spelling, replacement]) => value.replaceAll(spelling, replacement), text);

/** 🔍️ Recomputes a published tree's identity over its files, including its smallest modules. */
export function servedTreeDigest(tree, names, readText, hash) {
  const root = tree.slice(0, -17);
  return treeHash(names.map(name => entryHash(`${root}/${name}`,
    root === BUNDLES && textual(name) ? digest(replaceBundleName(readText(name), tree, blankBundles)) : hash(name))));
}

/** 📦️ Rewrites text in a private staging tree and returns its immutable folder names and file digests. */
export function release(names, files) {
  const hashes = new Map();
  const hash = name => {
    if (!hashes.has(name)) hashes.set(name, files.hash(name));
    return hashes.get(name);
  };
  const hashOf = names => treeHash(names.map(name => entryHash(name, hash(name))));
  const leaves = new Map(TREES.map(tree => [tree, under(names, tree)]).filter(([, files]) => files.length));
  const renamed = Object.fromEntries([...leaves].map(([tree, names]) => [tree, `${tree}.${hashOf(names)}`]));
  const bundles = under(names, BUNDLES);
  const textFiles = [...bundles, ...names.filter(name => !name.includes("/") && name.endsWith(".html"))].filter(textual);
  const rewrite = transform => {
    for (const name of textFiles) {
      const before = files.readText(name), after = transform(before);
      if (before === after) continue;
      files.writeText(name, after);
      hashes.delete(name);
    }
  };
  rewrite(text => rename(text, bundles.length ? {...renamed, [BUNDLES]: blankBundles} : renamed));
  if (bundles.length) {
    renamed[BUNDLES] = `${BUNDLES}.${hashOf(bundles)}`;
    rewrite(text => replaceBundleName(text, blankBundles, renamed[BUNDLES]));
  }
  const left = Object.keys(renamed).flatMap(tree => [...new Set([tree, encodeURI(tree)])]).map(escaped);
  const unnamed = new RegExp(`["'\x60(=]\\.?/(?:${left.join("|")})/[^"'\x60)]{0,80}`, "u");
  for (const name of textFiles) {
    const found = unnamed.exec(files.readText(name));
    if (found) throw new Error(`${name} still names a folder without its hash: ${found[0]}`);
  }
  const trees = Object.values(renamed).map(tree => `/${tree}/`);
  const large = Object.fromEntries(names.flatMap(name => {
    const slash = name.indexOf("/"), root = renamed[name.slice(0, slash)];
    return slash >= 0 && root && files.size(name) >= LARGE ? [[`/${root}${name.slice(slash)}`, hash(name)]] : [];
  }));
  return {trees, large};
}

/** 🧾️ What the store worker may answer from the browser's cache: this deployment and the one before it, whose pages may still be open. */
export const kept = (now, before) => ({ trees: [...new Set([...now.trees, ...(before?.trees ?? [])])], large: { ...before?.large, ...now.large } });

/** 🚦️ The files a first visit needs, in the order of `patterns`; `*` stands for one path segment or part of one, `**` for any depth. */
export function startup(files, patterns, describe) {
  const matches = pattern => new RegExp(`^${pattern.split("**").map(part => part.split("*").map(escaped).join("[^/]*")).join(".*")}$`, "u");
  const names = [...files].sort(), ordered = new Set();
  for (const pattern of patterns) {
    const matcher = matches(pattern);
    for (const name of names) if (matcher.test(name)) ordered.add(name);
  }
  return [...ordered].map(name => ({path: `/${name}`, ...describe(name)}));
}
