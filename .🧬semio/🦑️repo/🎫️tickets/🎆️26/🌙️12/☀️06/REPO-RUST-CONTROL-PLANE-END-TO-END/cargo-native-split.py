import json, os, re, shutil, sys
ROOT = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native"
os.chdir(ROOT)
UP10 = "../" * 10

CRATES = {
  "🛤️lanes": ("lanes", "Lane pool, volume measure and retention receipts of the native Cargo session.",
     ['semio-framework-hash.workspace = true', 'semio-framework-process-identity = { path = "%s🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust" }' % UP10, 'serde = { workspace = true, features = ["derive"] }', 'serde_json.workspace = true'],
     ['regex = "1"', 'sha2 = "0.10.9"']),
  "🛰️broker": ("broker", "Memory broker of the native Cargo session: admission laws, unit history and socket service.",
     ['semio-framework-repo-cargo-growth = { path = "../../../🌱️growth/📦️packages/🦀️rust" }', 'semio-framework-capacity-run-request = { path = "%s🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/📦️packages/🦀️rust" }' % UP10, 'serde = { workspace = true, features = ["derive"] }', 'serde_json.workspace = true'],
     []),
  "📸️capture": ("capture", "Capture of one Cargo invocation: observer, capacity refusal, attesting command, compilation graph and result.",
     ['semio-framework-hash.workspace = true', 'semio-framework-io-ordered-json = { path = "%s🔨️modules/🚪️io/📐️ordered-json/📦️packages/🦀️rust" }' % UP10, 'semio-framework-schema-validator.workspace = true', 'serde_json.workspace = true'],
     ['sha2 = "0.10.9"']),
  "🧾️receipts": ("receipts", "Provenance receipts of Cargo invocations: codec, leaves, Merkle root, observation and transport.",
     ['semio-framework-hash.workspace = true', 'semio-framework-io-ordered-json = { path = "%s🔨️modules/🚪️io/📐️ordered-json/📦️packages/🦀️rust" }' % UP10, 'semio-framework-repo-cargo-capture = { path = "../../../📸️capture/📦️packages/🦀️rust" }', 'serde_json.workspace = true'],
     ['sha2 = "0.10.9"']),
  "🔒️lock": ("lock", "Ensures Cargo.lock resolves its manifests before Cargo reads it.",
     ['semio-framework-hash.workspace = true', 'semio-framework-repo-cargo-lanes = { path = "../../../🛤️lanes/📦️packages/🦀️rust" }', 'semio-framework-toml-syntax = { path = "%s🔨️modules/📚️compiler/📖️syntax/📋️toml/📦️packages/🦀️rust" }' % UP10, 'serde = { workspace = true, features = ["derive"] }', 'serde_json.workspace = true'],
     ['regex = "1"', 'sha2 = "0.10.9"']),
  "🏭️generated-sources": ("generated-sources", "Regenerates generated Rust sources before Cargo reads them.",
     ['semio-framework-repo-cargo-lanes = { path = "../../../🛤️lanes/📦️packages/🦀️rust" }', 'semio-framework-toml-syntax = { path = "%s🔨️modules/📚️compiler/📖️syntax/📋️toml/📦️packages/🦀️rust" }' % UP10, 'serde = { workspace = true, features = ["derive"] }', 'serde_json.workspace = true'],
     []),
  "🖼️image-shards": ("image-shards", "Image shards of the native cache: layout, ledger, relief, recovery and the pass retry.",
     ['semio-framework-hash.workspace = true', 'semio-framework-io-ordered-json = { path = "%s🔨️modules/🚪️io/📐️ordered-json/📦️packages/🦀️rust" }' % UP10, 'semio-framework-native-image-shard-growth = { path = "%s🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/📦️packages/🦀️rust" }' % UP10, 'semio-framework-repo-cargo-lanes = { path = "../../../🛤️lanes/📦️packages/🦀️rust" }', 'serde = { workspace = true, features = ["derive"] }', 'serde_json.workspace = true'],
     ['regex = "1"', 'sha2 = "0.10.9"']),
  "🌱️seeded-lane": ("seeded-lane", "Seeded lane: prefetch of the unit closure from the fleet before Cargo and publication after it.",
     ['semio-framework-hash.workspace = true', 'semio-framework-repo-cargo-lanes = { path = "../../../🛤️lanes/📦️packages/🦀️rust" }', 'serde = { workspace = true, features = ["derive"] }', 'serde_json.workspace = true'],
     ['sha2 = "0.10.9"']),
}

def manifest(dir_, spec):
    slug, description, deps, dev = spec
    text = f'''[package]
name = "semio-framework-repo-cargo-{slug}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
workspace = "{'../' * 10}.."
description = "{description}"

[package.metadata.semio]
role = "framework"
id = "repo-cargo-{slug}"

[lib]
path = "../../🦀️.rs"

[dependencies]
''' + "\n".join(deps) + "\n"
    if dev: text += "\n[dev-dependencies]\n" + "\n".join(dev) + "\n"
    path = os.path.join(dir_, "📦️packages", "🦀️rust")
    os.makedirs(path, exist_ok=True)
    open(os.path.join(path, "Cargo.toml"), "w").write(text)

for dir_, spec in CRATES.items(): manifest(dir_, spec)

def move(src, dst):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    shutil.move(src, dst)

for name, dst in [("capture.json", "📸️capture"), ("capture-policy.json", "📸️capture"), ("receipt.json", "🧾️receipts"), ("receipt-policy.json", "🧾️receipts"), ("generated.json", "🏭️generated-sources"), ("lock.json", "🔒️lock"), ("retention.json", "🛤️lanes"), ("shards.json", "🖼️image-shards"), ("seed.json", "🌱️seeded-lane")]:
    move(f"🧬️schema/{name}", f"{dst}/🧬️schema/{name}")

full = json.load(open("🧬️schema/🔣️.json"))
defs = full["definitions"]
def piece(title, suffix, definitions, extra=None):
    out = {"$schema": full["$schema"], "$id": full["$id"] + suffix, "title": title, "definitions": definitions}
    return out
protocol = defs["Protocol"]["const"]
core = {"$schema": full["$schema"], "$id": full["$id"], "title": "Native repository Cargo session: phase ledger and session texts.", "definitions": {
  "Protocol": {"const": {"version": protocol["version"], "ledger": protocol["ledger"]}},
  "LedgerRow": defs["LedgerRow"], "Messages": defs["Messages"]}}
lanes = piece("Native repository Cargo lanes: pool protocol and lane record.", "/lanes", {
  "Protocol": {"const": {"version": protocol["version"], "lanes": protocol["lanes"]}}, "LaneRecord": defs["LaneRecord"], "UnitCache": defs["UnitCache"]})
broker = piece("Native repository Cargo broker: session directories, broker protocol and admission subset.", "/broker", {
  "Protocol": {"const": {"version": protocol["version"], "session": protocol["session"], "broker": protocol["broker"]}}, "Admission": defs["Admission"]})
def dump(path, value):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w").write(json.dumps(value, ensure_ascii=False, indent=2) + "\n")
dump("🧬️schema/🔣️.json", core)
dump("🛤️lanes/🧬️schema/🔣️.json", lanes)
dump("🛰️broker/🧬️schema/🔣️.json", broker)

move("🧪️tests/🌱️growth/🦀️.rs", "🛰️broker/🧪️tests/🌱️growth/🦀️.rs")
print("done")
