"""🪟 Replays the shared packed-load UI and per-page worker scope on the pinned renderer."""

import hashlib
import sys
from pathlib import Path


checkout = Path(sys.argv[1])
modules = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
packed = modules / "🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed"
runtime = modules / "📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts"

def guarded_replace(source, before, after):
    if after in source:
        return source
    if source.count(before) != 1:
        raise ValueError(f"Pinned shard setup changed at {before}")
    return source.replace(before, after)

destination = checkout / runtime
pinned = destination.read_text()
watch = "  if (typeof document !== \"undefined\" && !showUnsupportedBrowserV1(window, UNSUPPORTED_BROWSER_TEXTS_V1, browserSupportV1(window))) watchPackedLoadsV1(document);"
live = runtime.read_text()
assert live.count(watch) == 1
uses = [line for line in live.splitlines() if line.startswith("import { PACKED_LOAD_SCOPE_PREFIX }") or line.startswith("import { browserSupportV1, showUnsupportedBrowserV1, UNSUPPORTED_BROWSER_TEXTS_V1")]
assert len(uses) == 2
updated = "".join(line + "\n" for line in uses if line not in pinned) + pinned
updated = guarded_replace(updated, 'new Worker(shardWorkerUrl(), { type: "module" })', 'new Worker(shardWorkerUrl(), { type: "module", name: PACKED_LOAD_SCOPE_PREFIX + packedLoadScopeV1(document) })')
updated = guarded_replace(updated, "  if (sharedShardClient) return sharedShardClient;\n  assertShardJspiAvailable();", "  if (sharedShardClient) return sharedShardClient;\n" + watch + "\n  assertShardJspiAvailable();")

for leaf in ("🪟️notice/🟦️.ts", "🪟️notice/📖️texts/🔣️.json", "🧬️schema/🔣️.json", "📥️loader/🟦️.ts"):
    source = packed / leaf
    target = checkout / source
    data = source.read_bytes()
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.exists():
        existing = target.read_bytes()
        if existing == data:
            continue
        if leaf != "📥️loader/🟦️.ts" or hashlib.sha256(existing).hexdigest() != "513eb8319003230aa17e44836a81cf6056e8cd746d414ad52b31d64cee5641f2":
            raise ValueError(f"Pinned packed notice dependency changed at {source}")
    target.write_bytes(data)
if updated != pinned:
    destination.write_text(updated)
