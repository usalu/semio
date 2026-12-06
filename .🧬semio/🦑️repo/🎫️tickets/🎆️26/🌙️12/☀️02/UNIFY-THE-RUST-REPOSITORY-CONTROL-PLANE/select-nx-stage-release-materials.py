"""Bind public Stage, Units, dashboard and compiler owner inputs to a selected release."""
from hashlib import sha256
import json
from pathlib import Path

ticket = Path(__file__).parent
root = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
routes = ticket/"🗑️generated/routes"
paths = set(json.loads((routes/"stage-placement-release-expected.json").read_bytes()))
paths.update(json.loads((routes/"nx-stage-dashboard-debug-subject.json").read_bytes())["sourceMaterials"])
paths.update((ticket/"native-stage-cargo-metadata-materials.txt").read_text().splitlines())
paths.update((ticket/"native-nx-unit-emission-materials.txt").read_text().splitlines())
paths.update((ticket/"fleet-native-output-materials.txt").read_text().splitlines())
paths.update((ticket/"native-owned-graph-byte-visits-materials.txt").read_text().splitlines())
paths.update((ticket/"cargo-read-only-metadata-materials.txt").read_text().splitlines())
modules = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
for relative in (
    "📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🌊️stream/🧬️session.json",
    "📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🌊️stream/🦀️.rs",
    "📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🌊️stream/🟦️.ts",
    "📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🌊️stream/🔣️.json",
    "📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🌊️stream/🧬️.json",
    "📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🌊️stream/🐍️.py",
    "📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts",
    "📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs",
    "⌨️cli/🧫️fixtures/🚪️entrypoint/private-worker-selection.json",
    "🎛️dashboard/📊️fleet/📂️store/🦀️.rs", "🎛️dashboard/📊️fleet/🧪️tests/🔬️unit/🦀️.rs", "🎛️dashboard/📊️fleet/🧪️tests/🔬️unit/preview-record.json",
    "📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🏛️seal/🟦️.ts", "📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🏛️seal/🧪️tests/🟦️.ts",
    "📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🏛️seal/🧪️tests/🧫️fixtures/imports.json", "📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🔁️churn/🟦️.ts",
    "🤝️shared-worktree/🗺️topology/📖️reader/🟦️.ts", "🤝️shared-worktree/🗺️topology/🟦️.ts", "📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts",
    "📚️library/🏗️build/📸️snapshot/🟦️.ts","📚️library/🏗️build/📸️snapshot/🧮️digest/🟦️.ts","📚️library/🏗️build/📸️snapshot/📋️inventory/🪪️fingerprint/🟦️.ts",
    "📚️library/🏗️build/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts","📚️library/🏗️build/📸️snapshot/🧾️terminal/🧪️tests/🟦️.ts"
):
    paths.add(modules+relative)
paths.update(['🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🌊️stream/📦️packages/🦀️rust/Cargo.toml', '🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml', '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts', '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts', '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.test.ts', '🧰️framework/🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts', '🧰️framework/🔨️modules/🏃️process/📥️capture/📄️lines/🧪️tests/🔣️.json', '🧰️framework/🔨️modules/🏃️process/📥️capture/📄️lines/🧪️tests/🟦️.test.ts'])
paths.update(['🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json', '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts', '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/upload-timeout.json'])
digests = {name:sha256((root/name).read_bytes()).hexdigest() for name in sorted(paths)}
(routes/"nx-stage-release-expected.json").write_text(json.dumps(digests,ensure_ascii=False,indent=2)+"\n")
print(len(digests),"materials",digests["Cargo.lock"])
