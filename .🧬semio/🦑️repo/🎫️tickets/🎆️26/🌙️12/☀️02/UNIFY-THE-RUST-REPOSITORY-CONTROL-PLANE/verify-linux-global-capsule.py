"""📦 Verify recorded Linux release capsule identities with an independent CPIO reader."""
import gzip
from hashlib import file_digest, sha256
import json
from pathlib import Path
import stat
import sys

sys.dont_write_bytecode = True
from guest_capsule_archive import capsule_file


def read_exact(stream, size):
    data = stream.read(size)
    if len(data) != size:
        raise ValueError("Truncated Linux capsule member")
    return data


def verify_members(capsule, layer_offset, expected, identical):
    seen, modes, overlaps = {}, {}, {}
    with capsule.open("rb") as raw:
        raw.seek(layer_offset)
        with gzip.GzipFile(fileobj=raw) as stream:
            for _ in range(50_000):
                header = read_exact(stream, 110)
                if header[:6] != b"070701":
                    raise ValueError("Unknown Linux capsule archive format")
                values = [int(header[i:i + 8], 16) for i in range(6, 110, 8)]
                mode, size, name_size = values[1], values[6], values[11]
                if not 1 <= name_size <= 4096 or size > 1 << 30:
                    raise ValueError("Out-of-bounds Linux capsule member")
                encoded = read_exact(stream, name_size)
                if not encoded.endswith(b"\0"):
                    raise ValueError("Unterminated Linux capsule member name")
                name = encoded[:-1].decode("utf-8")
                read_exact(stream, -(110 + name_size) % 4)
                if name == "TRAILER!!!":
                    if size or seen != expected:
                        raise ValueError("Incomplete exact Linux capsule inputs")
                    return seen, overlaps
                if name in expected:
                    if not stat.S_ISREG(mode):
                        raise ValueError(f"Expected a regular physical Linux capsule input: {name}")
                    digest = sha256()
                    remaining = size
                    while remaining:
                        data = read_exact(stream, min(remaining, 1 << 20))
                        digest.update(data)
                        remaining -= len(data)
                    fingerprint = digest.hexdigest()
                    if name in seen:
                        if name not in identical or fingerprint != expected[name] or seen[name] != fingerprint or modes[name] != mode:
                            raise ValueError(f"Conflicting or unexpected Linux capsule input: {name}")
                        overlaps[name] = overlaps.get(name, 1) + 1
                    seen[name] = fingerprint
                    modes[name] = mode
                else:
                    stream.seek(size, 1)
                read_exact(stream, -size % 4)
    raise ValueError("Linux capsule member count exceeded the proof bound")


def main():
    guest, out = map(Path, sys.argv[1:3])
    flags=set(sys.argv[3:])
    assert len(flags)==len(sys.argv[3:]) and flags<={
        "--allow-identical-staged-asset-overlap", "--allow-failed"
    }
    ticket = Path(__file__).resolve().parent
    proof = json.loads(guest.read_bytes())
    passed=proof["exit"]==0
    assert proof["target"] == "aarch64-unknown-linux-musl"
    assert passed or "--allow-failed" in flags and proof["failures"]
    if passed:
        assert any(line.startswith("SEMIO_LINUX_MCP_GLOBAL_OPTIONS_PASS ") for line in proof["markers"])
        assert any(line.startswith("SEMIO_DEVCONTAINER_PASS") for line in proof["markers"])
    base = ticket / "🗑️generated" / "linux-guest" / "initramfs"
    serial = Path(proof["serial"])
    capsule = guest.with_name("probe-initrd")
    assert serial == guest.with_name("serial.log") and not serial.is_symlink() and not capsule.is_symlink()
    with serial.open("rb") as stream:
        assert file_digest(stream, "sha256").hexdigest() == proof["serialSha256"]
    size = base.stat().st_size
    expected = {"repo": proof["binary"], "probe": proof["mcpStageProbeSha256"],
                "mcp-global-options.json": proof["mcpGlobalOptionsCorpusSha256"], "mcp-stage-only": sha256(b"1").hexdigest()}
    if "mcpObserverDriverSha256" in proof:
        assert not passed or "SEMIO_LINUX_MCP_OBSERVER_PASS" in proof["markers"]
        if proof.get("mcpObserverHeld"):
            expected["observer/held"]=sha256(b"1").hexdigest()
            assert len(proof["mcpObserverAuthority"])>=6 and all(name.startswith("observer/authority/") for name in proof["mcpObserverAuthority"])
            expected.update(proof["mcpObserverAuthority"])
            if passed:
                held=[json.loads(line) for line in serial.read_text().splitlines() if line.startswith('{"case":"held-and-coalesced"')]
                assert held==[{"case":"held-and-coalesced","running":1,"finished":2,"coalesced":2,"sameSession":True}]
        expected["observer/verify-mcp-activity-headless.ts"] = proof["mcpObserverDriverSha256"]
        fixture = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json"
        expected["observer/" + fixture] = proof["mcpObserverFixtureSha256"]
    if "integratedAssets" in proof:
        assert not passed or "SEMIO_LINUX_NATIVE_STAGE_LOCK_PASS en de" in proof["markers"]
        expected.update(proof["integratedAssets"])
        if "integrated-release/fleet-output.mjs" in expected:
            assert all("integrated-release/"+name in expected for name in ("fleet-output-vectors.json","fleet-output-wire.json"))
            assert not passed or sum(marker.startswith("SEMIO_LINUX_NATIVE_FLEET_OUTPUT_PASS ") for marker in proof["markers"]) == 1
        if "integrated-release/native-graph-route-expectations.json" in expected:
            assert not passed or sum(marker.startswith("SEMIO_LINUX_NATIVE_GRAPH_REQUESTS_PASS ") for marker in proof["markers"]) == 1
    overlapping = proof.get("integratedAssets", {}) if "--allow-identical-staged-asset-overlap" in flags else {}
    with capsule_file(capsule) as resolved:
        seen, overlaps = verify_members(resolved, size + (-size % 4), expected, overlapping)
        with resolved.open("rb") as stream:
            capsule_sha = file_digest(stream, "sha256").hexdigest()
        record = dict(proof, inputs=seen, identicalAssetOccurrences=overlaps, capsuleSha256=capsule_sha, capsuleAllocatedBytes=resolved.stat().st_blocks * 512)
    out.write_text(json.dumps(record, indent=2) + "\n")
    print(capsule_sha, len(seen), "exact capsule inputs")


if __name__ == "__main__":
    main()
