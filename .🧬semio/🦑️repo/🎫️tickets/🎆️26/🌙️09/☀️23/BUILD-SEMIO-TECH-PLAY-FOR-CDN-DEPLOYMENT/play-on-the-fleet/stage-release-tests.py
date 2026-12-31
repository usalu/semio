new[G+"🏷️release/🔎️presence/🔣️.json"]=json.dumps({"catalog":"🧾️catalog.json","texts":{"en":{"title":"The apps of this version are not online yet","body":"This page belongs to version {release}, but its apps are not published there. Reload the page in a few minutes."},"de":{"title":"Die Apps dieser Version sind noch nicht online","body":"Diese Seite gehört zur Version {release}, deren Apps dort noch nicht veröffentlicht sind. Lade die Seite in ein paar Minuten neu."}}},ensure_ascii=False,indent=2)+"\n"
new[G+"🏷️release/🔎️presence/🟦️.ts"]='''import { publishedPageUrl, readPublishedPageOrigins } from "../../../../../../../🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🟦️.ts";
import { MODULE_PLUGIN_ROUTE } from "@semio-tech/plugin-registry/deployment";
import presence from "./🔣️.json" with { type: "json" };

/** 🔎️ Whether the plugins this app was published with are there: `unknown` when the host cannot be asked, which proves nothing. */
export type PlayReleasePresenceV1 = "published" | "missing" | "unknown";

/** 🏷️ The address of this app's own plugin catalog; a page that serves its plugins itself has no other host to ask. */
export function playReleaseCatalogUrlV1(origins: Readonly<Record<string, string>> = readPublishedPageOrigins()): string | undefined {
  const url = publishedPageUrl(`${MODULE_PLUGIN_ROUTE}/${presence.catalog}`, origins);
  return /^https?:/iu.test(url) ? url : undefined;
}

/** 🔎️ Asks for exactly the release this app names and never falls back to another one. */
export async function playReleasePresenceV1(url: string | undefined = playReleaseCatalogUrlV1(), ask: typeof fetch = fetch): Promise<PlayReleasePresenceV1> {
  if (url === undefined) return "published";
  try {
    const { ok, status } = await ask(url, { method: "HEAD", cache: "no-cache" });
    return ok ? "published" : status === 404 ? "missing" : "unknown";
  } catch { return "unknown"; }
}

/** 🗣️ What a visitor reads when the release is missing, in both languages. */
export function playReleaseTextsV1(url: string): readonly Readonly<{ language: "en" | "de"; title: string; body: string }>[] {
  const release = /\\/r\\/([a-f0-9]{16})\\//u.exec(url)?.[1] ?? "?";
  return (["en", "de"] as const).map(language => ({ language, title: presence.texts[language].title, body: presence.texts[language].body.replace("{release}", release) }));
}
'''
edit(P+"🟦️.tsx",
 ('import { mountUiRoot, useUiMemo as useMemo, useUiState as useState }','import { mountUiRoot, useUiEffect as useEffect, useUiMemo as useMemo, useUiState as useState }'),
 ('import { PLAY_SITE } from "./🔨️modules/🧩️runtime/📇️catalog/🟦️.ts";\n','import { PLAY_SITE } from "./🔨️modules/🧩️runtime/📇️catalog/🟦️.ts";\nimport { playReleaseCatalogUrlV1, playReleasePresenceV1, playReleaseTextsV1 } from "./🔨️modules/📦️site/📄pages/🏷️release/🔎️presence/🟦️.ts";\n'),
 ('''/** 🗣️ An absent supported user source''','''/** 🏷️ Says that the plugins of exactly this version are not published, instead of loading those of another one. */
function PlayReleaseMissing({ url }: { readonly url: string }) {
  return <main role="alert" className="flex min-h-screen flex-col items-center justify-center gap-single p-single text-center" data-slot="play-release-missing">
    {playReleaseTextsV1(url).map(text => <section key={text.language} lang={text.language}><h1>{text.title}</h1><p>{text.body}</p></section>)}
  </main>;
}

/** 🗣️ An absent supported user source'''),
 ('''  const [locale, setLocale] = useState<ShellLocale | null>(requestedLocale);
''','''  const [locale, setLocale] = useState<ShellLocale | null>(requestedLocale);
  const [missing, setMissing] = useState<string | undefined>(undefined);
  useEffect(() => {
    let shown = true;
    const url = playReleaseCatalogUrlV1();
    void playReleasePresenceV1(url).then(presence => { if (shown && presence === "missing") setMissing(url); });
    return () => { shown = false; };
  }, []);
  if (missing) return <PlayReleaseMissing url={missing}/>;
'''))
TOKEN="semio-play-release-of-the-plugins"
rel={"version":1,"description":"🏷️ The name of a release from its plugin files, and the finished app with that name entered.","releases":[
 {"name":"two files, ordered by the bytes of the path","files":{"🧩️extension-modules/b.js":"b","🔌️plugin-modules/a.wasm":"a"}},
 {"name":"the same bytes elsewhere are another release","files":{"🧩️extension-modules/b.js":"b","🔌️plugin-modules/c.wasm":"a"}},
 {"name":"one file","files":{"🔌️plugin-modules/a.wasm":"a"}}],
 "app":{"release":"0123456789abcdef","files":{
  "index.html":"<script type=\"module\" src=\"./assets/🌐️-AAAA1111.js\"></script><link href=\"./assets/🌐️-CCCC3333.css\">",
  "404.html":"<script type=\"module\" src=\"./assets/🌐️-AAAA1111.js\"></script>",
  "assets/🌐️-AAAA1111.js":"import{b}from\"./chunk-BBBB2222.js\";new Worker(new URL(\"tile-DDDD4444.js\",import.meta.url));const d=[\"assets/chunk-BBBB2222.js\",\"assets/pure-EEEE5555.js\"];",
  "assets/chunk-BBBB2222.js":"export const b='{\"/🔌️plugin-modules\":\"https://modules.assets.semio-tech.com/r/"+TOKEN+"\"}';",
  "assets/tile-DDDD4444.js":"import\"./chunk-BBBB2222.js\";",
  "assets/pure-EEEE5555.js":"export const n='my-chunk-BBBB2222.jsx';",
  "assets/🌐️-CCCC3333.css":"body{}"},
  "renamed":["assets/🌐️-AAAA1111.js","assets/chunk-BBBB2222.js","assets/tile-DDDD4444.js"]}}
new[G+"🏷️release/🧪️tests/🔣️.json"]=json.dumps(rel,ensure_ascii=False,indent=2)+"\n"
new[G+"🏷️release/🧪️tests/🟦️.ts"]='''import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import corpus from "./🔣️.json" with { type: "json" };
import presence from "../🔎️presence/🔣️.json" with { type: "json" };
import { bindPlayReleaseV1, PLAY_RELEASE_PLACEHOLDER, playReleaseFolderV1, playReleaseOfV1, publishedPlayModulesRootV1 } from "../🟦️.ts";
import { playReleasePresenceV1, playReleaseTextsV1 } from "../🔎️presence/🟦️.ts";
import { PLAY_MODULE_CATALOG_FILE, playModuleCatalogFindingsV1, playPageOrigins, publishPlayPages } from "../../🟦️.ts";
import { COMPONENT_RECEIPT_FILE, COMPONENT_RECEIPT_SCHEMA_ID, COMPONENT_TARGET, encodeComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { compressBrowserCore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts";

const inFolder = <T>(run: (root: string) => T): T => { const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "play-release-")); try { return run(root); } finally { rmSync(root, { recursive: true, force: true }); } };
const put = (root: string, files: Readonly<Record<string, string>>): void => { for (const [path, text] of Object.entries(files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); } };
const read = (root: string): Record<string, string> => Object.fromEntries((readdirSync(root, { recursive: true, withFileTypes: true })).filter(entry => entry.isFile()).map(entry => { const path = join(entry.parentPath, entry.name); return [path.slice(root.length + 1), readFileSync(path, "utf8")] as const; }).sort());
const releaseOf = (files: Readonly<Record<string, string>>): string => playReleaseOfV1(Object.keys(files), path => Buffer.from(files[path]!));

/** 🏷️ The corpus is computed here and by the Python model this test starts (`🐍️.py`, hashlib and re). */
test("release names and the bound app agree with the independent model", () => inFolder(root => {
  put(root, corpus.app.files);
  const names = bindPlayReleaseV1(root, corpus.app.release), app = read(root);
  expect(names).toHaveLength(corpus.app.renamed.length);
  const model = Bun.spawnSync(["python3", "-I", join(import.meta.dir, "🐍️.py"), join(import.meta.dir, "🔣️.json"), PLAY_RELEASE_PLACEHOLDER]);
  expect(model.stderr.toString()).toBe("");
  expect(JSON.parse(model.stdout.toString())).toEqual({ releases: corpus.releases.map(row => releaseOf(row.files)), app });
  expect(Object.values(app).some(text => text.includes(PLAY_RELEASE_PLACEHOLDER))).toBe(false);
}));

test("no page and no script holds or asks for a script of the old name", () => inFolder(root => {
  put(root, corpus.app.files);
  bindPlayReleaseV1(root, corpus.app.release);
  const app = read(root), asked = Object.entries(app).flatMap(([path, text]) => [...text.matchAll(/["'`/]([^"'`/]+\\.js)(?=["'`?#])/gu)].map(hit => [path, hit[1]!] as const));
  for (const path of corpus.app.renamed) expect(Object.keys(app)).not.toContain(path);
  expect(asked.length).toBeGreaterThan(corpus.app.renamed.length);
  for (const [path, name] of asked) expect(Object.keys(app), `${path} asks for ${name}`).toContain(`assets/${name}`);
}));

test("equal plugins keep their release, any changed byte or path gives another one", () => {
  const files = corpus.releases[0]!.files as Record<string, string>, first = releaseOf(files);
  expect(releaseOf(Object.fromEntries(Object.entries(files).reverse()))).toBe(first);
  expect(new Set(corpus.releases.map(row => releaseOf(row.files))).size).toBe(corpus.releases.length);
});

test("an app that names no release is refused", () => inFolder(root => {
  put(root, { "assets/app.js": "export{}", "index.html": "x" });
  expect(() => bindPlayReleaseV1(root, corpus.app.release)).toThrow("names no release");
}));

test("the published pages put the plugins, the worker and the app's address into one release folder", () => inFolder(root => {
  const site = join(root, "site"), pages = join(root, "pages"), worker = "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";
  put(site, { ...corpus.app.files, [worker]: "export{};", "🔌️plugin-modules/cad/core.wasm": "wasm", "mesh/a.glb": "mesh" });
  const release = releaseOf({ [worker]: "export{};", "🔌️plugin-modules/cad/core.wasm": "wasm" });
  publishPlayPages(site, pages, "play.semio-tech.com");
  const modules = publishedPlayModulesRootV1(join(pages, "modules"));
  expect(modules).toBe(join(pages, "modules", playReleaseFolderV1(release)));
  expect(readFileSync(join(modules, "🔌️plugin-modules/cad/core.wasm"), "utf8")).toBe("wasm");
  expect(readFileSync(join(pages, "play", playReleaseFolderV1(release), worker), "utf8")).toBe(readFileSync(join(modules, worker), "utf8"));
  expect(readFileSync(join(modules, worker), "utf8")).toContain(`https://modules.assets.semio-tech.com/r/${release}`);
  expect(Object.values(read(join(pages, "play"))).join("")).toContain(`https://modules.assets.semio-tech.com/r/${release}`);
  expect(readFileSync(join(pages, "media", "mesh/a.glb"), "utf8")).toBe("mesh");
  const origins = playPageOrigins("play.semio-tech.com", release);
  expect(origins["/mesh"]).toBe("https://media.assets.semio-tech.com");
  expect(origins["/🧩️extension-modules"]).toBe(`https://modules.assets.semio-tech.com/r/${release}`);
  mkdirSync(join(pages, "modules", "r", "f".repeat(16)));
  expect(() => publishedPlayModulesRootV1(join(pages, "modules"))).toThrow("found 2");
}));

test("the same plugin compresses to the same bytes, so git keeps an unchanged one only once", async () => {
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "play-release-"));
  try {
    writeFileSync(join(root, "core.wasm"), Buffer.from("plugin ".repeat(20_000)));
    for (const name of ["first", "second"]) await compressBrowserCore(join(root, "core.wasm"), join(root, name));
    const first = readFileSync(join(root, "first"));
    expect(first.equals(readFileSync(join(root, "second")))).toBe(true);
    expect(first.readUInt32LE(4)).toBe(0);
    const model = Bun.spawnSync(["python3", "-I", "-c", "import gzip,sys;print(gzip.open(sys.argv[1]).read()==open(sys.argv[2],'rb').read())", join(root, "first"), join(root, "core.wasm")]);
    expect(model.stdout.toString().trim()).toBe("True");
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("the module catalog must agree with the published receipt in every claim and in the plugin it names", () => inFolder(root => {
  const claims = { profile: "release", wasmSha256: "a".repeat(64), wasmBytes: 8, semanticDescriptorSha256: "b".repeat(64), sourceTreeDigest: "c".repeat(64), provenanceSha256: "d".repeat(64) } as const;
  const receipt = encodeComponentReceiptV1({ schema: COMPONENT_RECEIPT_SCHEMA_ID, pluginId: "cad", packageId: "semio:cad", target: COMPONENT_TARGET, toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", ...claims } as Parameters<typeof encodeComponentReceiptV1>[0]);
  const files = [{ path: COMPONENT_RECEIPT_FILE, sha256: createHash("sha256").update(receipt).digest("hex"), bytes: Buffer.byteLength(receipt) }], folder = playReleaseFolderV1(corpus.app.release);
  const findings = (change: object, pluginId = "cad"): readonly string[] => {
    put(root, { [`modules/${folder}/🔌️plugin-modules/cad/${COMPONENT_RECEIPT_FILE}`]: receipt, [`modules/${folder}/🔌️plugin-modules/${PLAY_MODULE_CATALOG_FILE}`]: JSON.stringify({ schemaVersion: 1, modules: [{ pluginId, route: "🔌️plugin-modules", directory: "cad", receipt: { ...claims, ...change }, files }] }) });
    return playModuleCatalogFindingsV1(root);
  };
  expect(findings({})).toEqual([]);
  for (const change of [{ profile: "prototype" }, { wasmBytes: 9 }, ...["wasmSha256", "semanticDescriptorSha256", "sourceTreeDigest", "provenanceSha256"].map(claim => ({ [claim]: "e".repeat(64) }))]) expect(findings(change), JSON.stringify(change)).toEqual(["cad: published receipt is not the bound receipt"]);
  expect(findings({}, "draw")).toEqual(["draw: published receipt is not the bound receipt"]);
}));

test("only a 404 of exactly this release counts as missing", async () => {
  const url = `https://modules.assets.semio-tech.com/r/${corpus.app.release}/x`, asked: string[] = [];
  const answer = (status: number): typeof fetch => (async (input: RequestInfo | URL) => { asked.push(String(input)); return new Response(null, { status }); }) as typeof fetch;
  expect(presence.catalog).toBe(PLAY_MODULE_CATALOG_FILE);
  expect(await playReleasePresenceV1(url, answer(200))).toBe("published");
  expect(await playReleasePresenceV1(url, answer(404))).toBe("missing");
  expect(await playReleasePresenceV1(url, answer(503))).toBe("unknown");
  expect(await playReleasePresenceV1(url, (async () => { throw new TypeError("offline"); }) as unknown as typeof fetch)).toBe("unknown");
  expect(await playReleasePresenceV1(undefined, answer(404))).toBe("published");
  expect(asked).toEqual([url, url, url]);
  const texts = playReleaseTextsV1(url);
  expect(texts.map(text => text.language)).toEqual(["en", "de"]);
  for (const text of texts) expect(text.body).toContain(corpus.app.release);
});
'''
new[G+"🏷️release/🧪️tests/🐍️.py"]='''"""🏷️ Independent model of the release name and of the bound app: hashlib for the name, re for the references. usage: 🐍️.py CORPUS.json PLACEHOLDER; prints {"releases": [...], "app": {path: text}}."""
import hashlib
import json
import re
import sys

corpus = json.load(open(sys.argv[1], encoding="utf8"))
token = sys.argv[2]


def release(files):
    rows = sorted((path.encode("utf8"), hashlib.sha256(text.encode("utf8")).hexdigest()) for path, text in files.items())
    return hashlib.sha256(b"".join(digest.encode() + b"  " + path + b"\\n" for path, digest in rows)).hexdigest()[:16]


def bind(files, name):
    scripts = {path.split("/")[-1]: text for path, text in files.items() if path.startswith("assets/") and path.endswith(".js")}
    refers = {here: {there for there in scripts if there != here and re.search(r"""["'`/]""" + re.escape(there) + r"""["'`?#]""", text)} for here, text in scripts.items()}
    touched = {here for here, text in scripts.items() if token in text}
    while True:
        more = {here for here in scripts if refers[here] & touched} - touched
        if not more:
            break
        touched |= more
    named = {here: here[:-3] + "-" + name + ".js" for here in touched}

    def text_of(text):
        for here, there in named.items():
            text = re.sub(r"""(["'`/])""" + re.escape(here) + r"""(?=["'`?#])""", lambda hit: hit[1] + there, text)
        return text.replace(token, name)

    return {("assets/" + named[path.split("/")[-1]] if path.split("/")[-1] in named else path): text_of(text) if path.endswith(".html") or path.split("/")[-1] in named else text for path, text in files.items()}


if set(corpus["app"]["renamed"]) != {path for path in corpus["app"]["files"] if path not in bind(corpus["app"]["files"], corpus["app"]["release"])}:
    sys.exit("the corpus names other renamed files")
print(json.dumps({"releases": [release(row["files"]) for row in corpus["releases"]], "app": bind(corpus["app"]["files"], corpus["app"]["release"])}, ensure_ascii=False))
'''
J=P+"🧪️tests/🕸️release-job-graph/"
edit(J+"🟦️.ts",
 ('import { publishPlayPages } from "../../🔨️modules/📦️site/📄pages/🟦️.ts";','import { publishPlayPages } from "../../🔨️modules/📦️site/📄pages/🟦️.ts";\nimport { PLAY_RELEASE_PLACEHOLDER } from "../../🔨️modules/📦️site/📄pages/🏷️release/🟦️.ts";'),
 ('?? []) put(file, id);','?? []) put(file, id === "bundle" ? `"${PLAY_RELEASE_PLACEHOLDER}"` : id);'))
edit(J+"🐍️.py",
 ("import json\nimport pathlib\n","import hashlib\nimport json\nimport pathlib\n"),
 ("listing = []\nfor page, files in pages.items():\n",'''texts = {file: owner for table in (dist["contributions"], dist["passContributions"]) for owner, files in table.items() for file in files}
digests = sorted((file.encode("utf8"), hashlib.sha256(texts[file].encode("utf8")).hexdigest()) for file in pages["modules"])
release = hashlib.sha256(b"".join(digest.encode() + b"  " + file + b"\\n" for file, digest in digests)).hexdigest()[:16]
pages["modules"] = {f"r/{release}/{file}" for file in pages["modules"]}
pages["play"] = {re.sub(r"^(assets/.+)(\\.js)$", rf"\\1-{release}\\2", file) if texts[file] == "bundle" else file for file in pages["play"]}
listing = []
for page, files in pages.items():
'''))
c=json.loads(live(J+"🔣️.json"));d=c["dist"];mods={f:o for t in(d["contributions"],d["passContributions"]) for o,fs in t.items() for f in fs if f.split("/")[0] in d["families"]["modules"]}
rr=hashlib.sha256(b"".join(hashlib.sha256(o.encode()).hexdigest().encode()+b"  "+f.encode()+b"\n" for f,o in sorted(mods.items(),key=lambda x:x[0].encode()))).hexdigest()[:16]
t=live(J+"🔣️.json")
for e in d["expected"]:
    top=e.split("/",1)
    if top[0]=="modules" and top[1] in mods:n=f"modules/r/{rr}/{top[1]}"
    elif e=="play/assets/app.js":n=f"play/assets/app-{rr}.js"
    else:continue
    q=json.dumps(e,ensure_ascii=False);assert t.count(q)==1,(e,t.count(q));t=t.replace(q,json.dumps(n,ensure_ascii=False))
new[J+"🔣️.json"]=t;ex=json.loads(t)["dist"]["expected"]
if [tuple(x.split("/")) for x in ex]!=sorted(tuple(x.split("/")) for x in ex):print("ORDER of expected must be renewed")
H=P+"🧪️tests/🧪️playpages/🟦️.ts"
edit(H,
 ('import { mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";','import { mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";'),
 ('  describe("play CDN pages", () => {\n','  const releaseIn = (pages: string): string => readdirSync(join(pages, "modules", "r"))[0]!;\n  const released = (url: string, release: string): string => url.replace("https://modules.assets.semio-tech.com/", `https://modules.assets.semio-tech.com/r/${release}/`);\n\n  describe("play CDN pages", () => {\n'),
 ('''        const worker = readFileSync(join(pages, "play", workerPath), "utf8");
        expect(worker).toBe(readFileSync(join(pages, "modules", workerPath), "utf8"));''','''        const release = releaseIn(pages), worker = readFileSync(join(pages, "play", "r", release, workerPath), "utf8");
        expect(worker).toBe(readFileSync(join(pages, "modules", "r", release, workerPath), "utf8"));'''),
 ('expect(imports?.[1]).toBe(corpus.worker.importUrl);','expect(imports?.[1]).toBe(released(corpus.worker.importUrl, release));'),
 ('expect(requests.at(-1)?.input).toBe(row.output);','expect(requests.at(-1)?.input).toBe(released(row.output, release));'),
 ('''          const url = new URL(row.input, corpus.pageOrigin);
          const expected = new OracleURL(row.output, corpus.pageOrigin).href;''','''          const url = new URL(row.input, corpus.pageOrigin);
          const expected = new OracleURL(new OracleURL(row.input, corpus.pageOrigin).origin === corpus.pageOrigin ? released(row.output, release) : row.output, corpus.pageOrigin).href;'''),
 ('const worker = readFileSync(join(pages, "play", corpus.worker.path), "utf8");','const release = releaseIn(pages), worker = readFileSync(join(pages, "play", "r", release, corpus.worker.path), "utf8");'),
 ('specifier: row.publishedUrl })));','specifier: row.publishedUrl && released(row.publishedUrl, release) })));'))
