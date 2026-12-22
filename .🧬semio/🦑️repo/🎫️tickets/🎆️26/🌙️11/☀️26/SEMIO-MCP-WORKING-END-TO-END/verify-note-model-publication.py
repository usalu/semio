"""🔍️ Independently verify the identity of a completed Note model publication."""
import hashlib
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read_prefix(path, size):
    with path.open("rb") as stream:
        return stream.read(size)


def main():
    key = "6d8a4f7ae2584b94ed7f1643"
    default = Path(".cache/b/p/m/browser/prototype/component-models") / key / "head.json"
    head_path = Path(sys.argv[1]) if len(sys.argv) == 2 else default
    raw_head = head_path.read_bytes()
    head = json.loads(raw_head)
    require(set(head) == {"version", "generation", "previous"} and head["version"] == 1, "unexpected model head")
    require(isinstance(head["previous"], list) and len(head["previous"]) <= 16, "invalid previous generation list")
    generations = [head["generation"], *head["previous"]]
    require(all(re.fullmatch(r"[a-f0-9]{24}", name) for name in generations) and len(set(generations)) == len(generations), "invalid or repeated generation")
    require(head_path.parent.name == key and head_path.name == "head.json", "head is outside the Note model directory")

    path = head_path.parent / head["generation"]
    component, descriptor, pack, receipt_path, sources_path, contract_path, emitter_path, actor_path, actor_receipt_path = [
        path / name for name in (
            "📦️component.wasm", "🔣️.json", "🛂️.descriptor.semio", "🧾️receipt.json", "🧾️sources.json",
            "semio-host-guest-contract.json", "emitter.json", "📦️actor.semio", "🌱️actor.json",
        )
    ]
    required = {component, descriptor, pack, receipt_path, sources_path, contract_path}
    marker_path = path / ".semio-artifact.json"
    require(marker_path.is_file() and not marker_path.is_symlink(), "model artifact marker is unavailable")
    marker = json.loads(marker_path.read_bytes())
    actual = set(path.iterdir()) - {marker_path}
    owner = "🌎️hub/🧩️compositions/🗒️note/🧩️component/📦️packages/🦀️rust/Cargo.toml:component-model"
    require(marker["version"] == 1 and marker["owner"] == owner, "wrong marker identity")
    require(sorted(marker["files"]) == sorted(file.name for file in actual), "marker and actual file rosters disagree")
    optional = ({emitter_path} if emitter_path in actual else set()) | ({actor_path, actor_receipt_path} if actual & {actor_path, actor_receipt_path} else set())
    require(actual == required | optional and all(file.is_file() and not file.is_symlink() for file in actual), "unexpected model artifact roster")

    receipt = json.loads(receipt_path.read_bytes())
    sources = json.loads(sources_path.read_bytes())
    contract = json.loads(contract_path.read_bytes())
    descriptor_json = json.loads(descriptor.read_bytes())
    require(receipt["pluginId"] == descriptor_json["manifest"]["pluginId"] == "note", "model is not Note")
    require(receipt["packageId"] == descriptor_json["packageId"] == "semio:note", "component package and descriptor package differ from Note")
    require((receipt["profile"], receipt["target"]) == ("prototype", "wasm32-wasip2"), "wrong model profile or target")
    require(read_prefix(component, 8) == bytes.fromhex("0061736d0d000100"), "invalid component header")
    wasm_hash = digest(component)
    require(receipt["wasmSha256"] == wasm_hash and receipt["wasmBytes"] == component.stat().st_size, "Wasm bytes differ from receipt")
    descriptor_hash = digest(pack)
    require(receipt["semanticDescriptorSha256"] == descriptor_hash, "semantic descriptor hash differs from receipt")
    rows = sources["rows"]
    require(rows and all(isinstance(row, list) and len(row) == 2 and isinstance(row[0], str)
                         and (row[1] is None or re.fullmatch(r"[a-f0-9]{64}", row[1])) for row in rows), "malformed source rows")
    require(len({row[0] for row in rows}) == len(rows), "repeated source paths")
    require(rows == sorted(rows, key=lambda row: (row[0] + "\0" + (row[1] or "")).encode()), "sources are not in digest order")
    source_digest = hashlib.sha256(json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
    require(source_digest == sources["sourceTreeDigest"] == receipt["sourceTreeDigest"], "source rows differ from receipt")
    require(contract["schema"] == "semio.host-guest-contract-identity/v1" and re.fullmatch(r"[a-f0-9]{64}", contract["digest"]), "invalid host-guest identity")

    actor_hash = None
    if actor_path in actual:
        actor_receipt = json.loads(actor_receipt_path.read_bytes())
        require(set(actor_receipt) == {"version", "componentSha256", "imageSha256", "imageBytes"}
                and actor_receipt["version"] == 1, "unexpected prepared actor receipt")
        actor_hash = digest(actor_path)
        require(actor_receipt["imageSha256"] == actor_hash and actor_receipt["imageBytes"] == actor_path.stat().st_size, "prepared actor bytes differ from receipt")
        require(actor_receipt["componentSha256"] == wasm_hash, "prepared actor receipt binds a different component")
        require(read_prefix(actor_path, 41) == bytes.fromhex("53454d494f50410001" + wasm_hash), "prepared actor header binds a different component")
    emitter_hash = None
    if emitter_path in actual:
        emitter = json.loads(emitter_path.read_bytes())
        require(emitter["componentSha256"] == wasm_hash and emitter["semanticSha256"] == descriptor_hash, "emitter binding differs from model identity")
        pin = emitter["emitter"]
        require(set(emitter) == {"version", "componentSha256", "semanticSha256", "emitter"}
                and emitter["version"] == 1, "unexpected emitter binding")
        require(set(pin) == {"version", "mode", "platform", "binarySha256", "receiptSha256", "indexSha256"}
                and pin["version"] == 1 and pin["mode"] == "prototype", "unexpected emitter pin")
        emitter_hash = digest(emitter_path)

    parts = [digest(receipt_path), digest(sources_path), digest(contract_path), emitter_hash, actor_hash]
    generated = hashlib.sha256(json.dumps(parts, separators=(",", ":")).encode()).hexdigest()[:24]
    require(head["generation"] == generated and raw_head == head_path.read_bytes(), "model generation does not bind the evidence or head changed")
    print(json.dumps({
        "head": str(head_path), "generation": generated, "receipt": receipt,
        "sourceRows": len(sources["rows"]), "hostGuestContract": contract,
        "jsonDescriptorSha256": digest(descriptor), "actorSha256": actor_hash, "emitterBindingSha256": emitter_hash,
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
