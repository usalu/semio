"""🧾️ Prepare a guarded browser-document proposal without changing production files."""

from difflib import unified_diff
from pathlib import Path
import json

root = Path.cwd()
ticket = Path(__file__).parent
dev = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev")
changes = {}


def change(path, before, after):
    """✂️ Require one exact current-source anchor before proposing a replacement."""
    path = Path(path)
    current = changes.get(path, (root / path).read_text())
    if current.count(before) != 1:
        raise ValueError(f"Expected one anchor in {path}")
    changes[path] = current.replace(before, after, 1)


schema = dev / "🌐️site/🧬️schema/🔣️.json"
change(schema, '    "releaseAssets": {\n      "type": "boolean",\n      "description": "Publish immutable', '    "browserDocuments": {\n      "type": "boolean",\n      "description": "Keep the site documents in the application-owned browser store."\n    },\n    "releaseAssets": {\n      "type": "boolean",\n      "description": "Publish immutable')
pages = dev / "🌐️site/📄️pages/🟦️.ts"
change(pages, "releaseAssets?: boolean; staticLocalStorage?: boolean;", "releaseAssets?: boolean; staticLocalStorage?: boolean; browserDocuments?: boolean;")
site = Path("✏️s/🧑‍💻dev/🎭️variants/🧱️block/🌐️site/🔣️.json")
change(site, '  "staticLocalStorage": true,', '  "staticLocalStorage": true,\n  "browserDocuments": true,')
engines = dev / "🚚️distribution/🧩️engines/🟦️.ts"
helper = '''/** 🗄️ Projects an explicit local browser-document choice into the owned Vite child. */
export function siteBrowserDocumentEnvironmentV1(site: unknown, environment: Readonly<Record<string, string | undefined>>): Readonly<Record<string, string | undefined>> {
  if (site !== undefined && (site === null || typeof site !== "object" || Array.isArray(site))) throw new Error("Invalid site declaration");
  const choice = (site as { browserDocuments?: unknown } | undefined)?.browserDocuments;
  if (choice !== undefined && typeof choice !== "boolean") throw new Error("Invalid browser document declaration");
  const hub = environment.S_HUB_URL?.trim();
  const directory = environment.S_DATA_DIR?.trim();
  if (choice === true && (hub || (directory && directory !== "/@browser" && !directory.startsWith("/@browser/")))) throw new Error("Browser documents require a local browser directory and no hub");
  return { ...environment, VITE_S_BROWSER_STORE: choice === true ? "1" : "0" };
}

'''
change(engines, "/** 🎛️ Applies a site's declared engines", helper + "/** 🎛️ Applies a site's declared engines")
script = dev / "🚚️distribution/📜️script.ts"
change(script, "distributionArtifactInputsV1, siteEngineEnvironmentV1", "distributionArtifactInputsV1, siteEngineEnvironmentV1, siteBrowserDocumentEnvironmentV1")
change(script, "...siteEngineEnvironmentV1(site, process.env, contribution?.engines), SEMIO_STATIC_SITE", "...siteBrowserDocumentEnvironmentV1(site, siteEngineEnvironmentV1(site, process.env, contribution?.engines)), SEMIO_STATIC_SITE")
change(script, "SEMIO_SITE_ENGINES: environment.SEMIO_SITE_ENGINES, SEMIO_STATIC_SITE:", "SEMIO_SITE_ENGINES: environment.SEMIO_SITE_ENGINES, VITE_S_BROWSER_STORE: environment.VITE_S_BROWSER_STORE, SEMIO_STATIC_SITE:")
tests = dev / "🚚️distribution/🧪️tests/🎯️selection/🟦️.test.ts"
change(tests, 'import { distributionSelectionV1, distributionStaticSiteV1 } from "../../📜️script.ts";', '''import { distributionSelectionV1, distributionStaticSiteV1 } from "../../📜️script.ts";
import { siteBrowserDocumentEnvironmentV1 } from "../../🧩️engines/🟦️.ts";
import { productionBrowserInputHash } from "../../⚙️inputs/🟦️.ts";
import browserDocuments from "./🔣️browser-documents.json" with { type: "json" };''')
changes[tests] += '''
test("site document ownership is explicit and refuses incompatible destinations", () => {
  for (const row of browserDocuments.cases) {
    if ("reject" in row) expect(() => siteBrowserDocumentEnvironmentV1(row.site, row.environment)).toThrow();
    else expect(siteBrowserDocumentEnvironmentV1(row.site, row.environment).VITE_S_BROWSER_STORE).toBe(row.expected);
  }
});

test("Vite production input identity includes the projected browser-document choice", async () => {
  const root = import.meta.dir;
  expect(await productionBrowserInputHash(root, { VITE_S_BROWSER_STORE: "1" })).not.toBe(await productionBrowserInputHash(root, { VITE_S_BROWSER_STORE: "0" }));
});
'''
fixture = dev / "🚚️distribution/🧪️tests/🎯️selection/🔣️browser-documents.json"
if (root / fixture).exists():
    raise ValueError(f"New fixture already exists: {fixture}")
changes[fixture] = json.dumps(json.loads((ticket / "🔣️browser-document-opt-in.json").read_text()), ensure_ascii=False, indent=2) + "\n"
owner_test = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🎟️writers/🧪️tests/🟦️.test.ts")
if (root / owner_test).exists():
    raise ValueError(f"New owner test already exists: {owner_test}")
changes[owner_test] = '''import { expect, test } from "bun:test";
import { createBrowserDocumentWritersV1 } from "../🟦️.ts";

test("a follower gets no writer epoch and cannot release an editor claim", async () => {
  let releases = 0;
  const writers = createBrowserDocumentWritersV1(async () => ({ claim: async () => ({ role: "viewer" as const }), epoch: () => undefined, release: () => { releases++; } }));
  const owner = { handle: {}, instanceId: 1 };
  let binding: Parameters<Parameters<typeof writers.open>[3]>[0] | undefined;
  await writers.open("document", owner, new AbortController().signal, async value => { binding = value; return true; });
  expect(binding?.epoch).toBeUndefined();
  expect(writers.binding("document", owner).epoch).toBeUndefined();
  await writers.release(binding!);
  expect(releases).toBe(0);
});
'''
output = ticket / "🗑️generated/📄️browser-documents.patch"
output.parent.mkdir(parents=True, exist_ok=True)
patch = []
for path, after in changes.items():
    if len(str(root / path)) > 256:
        raise ValueError(f"Path exceeds limit: {path}")
    target = root / path
    before = target.read_text() if target.exists() else ""
    patch.extend(unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=f"a/{path}" if before else "/dev/null", tofile=f"b/{path}"))
output.write_text("".join(patch))
print(f"Prepared {len(changes)} guarded changes in {output}")
