"""🧩 Restore the shared mounted archive and replay call chain against its sealed source."""

from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
from stat import S_IMODE
from tempfile import TemporaryDirectory


MODULES = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
ARCHIVE = MODULES / "🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs"
LADDER = MODULES / "🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs"
REPLAY = MODULES / "🏪️store/🏗️initialization/🔁️replay/🦀️.rs"
BASE_LADDER = "20c5f12a7eed1444478f6bc8db01a2ac1327e94d52cb2f3af9268423e65277b2"
LIVE_LADDER = "c849eece40ab46d169e4106d426b95f1b501420a4f00a6899a3a3e309202aa6d"
BASE_REPLAY = "536d2c90c4c15dc1d36c7cfd2969bb295c03656adc791622e4c6ed8278870457"
LIVE_REPLAY = "f59ef6616b54a0780db15cf812b50509ee62e6a4dcc76f17924f4041dfbd7508"
HYDRATION = MODULES / "🏪️store/🧾️document/📜️history/💧️hydration/🚶️hydration-step"
CATALOG_CHANGES = [
    (HYDRATION / "🦀️.rs", "7c2a60a7b2d81fc3426919a9623c50462cc74e38409d1fdd7a91ea0d307cf461", "dc6b9305b063e175a4e6a75f1bcac1428c090b93c6b03c378e814c36b9da593a"),
    (HYDRATION / "🏁️retirement-and-finish/🦀️.rs", "0389681c9a47321f9379b3cfd007d584c98dd6fcd378b0ff8b8758462e4506cc", "cb453fb98abd6c697c1d66406450f4d47f6194cab150fbaec70751b9ba468351"),
]


def verified_text(path, expected):
    blob = path.read_bytes()
    if sha256(blob).hexdigest() != expected:
        raise ValueError(f"{path} changed since the coherence audit")
    return blob.decode()


def replace_once(text, before, after):
    if text.count(before) != 1:
        raise ValueError(f"Expected exactly one {before[:80]}")
    return text.replace(before, after)


def repaired_archive(base, live):
    policy = "/// 📜️ The History read policy of a whole-document archive: one parent SPR within the archive ceiling, one member envelope page directory per record.\n"
    test_import = "#[cfg(test)]\nuse protocol::codec::HISTORY_MINIMUM_FRAME_BYTES;\n"
    if test_import + "\n" + policy not in live:
        raise ValueError("Live archive lacks the reviewed history-policy docstring adjustment")
    return replace_once(base, policy + test_import, test_import + "\n" + policy)


def repaired_ladder(base, live):
    gather_start = "fn gather_history_bytes("
    head_doc = "/// 📇️ Checks the history head"
    gathered = live[live.index(gather_start):live.index(head_doc)]
    test = "\n#[cfg(test)]\nmod head_gather_tests"
    previous = "    let paged = paged.and_then(|source| (0..source.original_source_identity().extent).map(|index| source.byte_at(index)).collect::<Option<Vec<u8>>>());"
    revised = "    let paged = paged.and_then(gather_history_bytes);"
    if revised not in live or test in base:
        raise ValueError("Live page-gather change is no longer the reviewed version")
    return replace_once(replace_once(base, head_doc, gathered + head_doc), previous, revised) + live[live.index(test):]


def repaired_replay(base, live):
    causal = "            if seeded&&!skipped{let mut bytes=[0u8;256];"
    old_line, = (line for line in base.splitlines() if line.startswith(causal))
    live_line, = (line for line in live.splitlines() if line.startswith(causal))
    if "Err(semio_os_spr::MutationDagError::Capacity)" not in live_line:
        raise ValueError("Live causal-capacity edit changed")
    return replace_once(base, old_line, live_line)


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("base_archive_digest")
    parser.add_argument("live_archive_digest")
    parser.add_argument("--catalog-source", required=True, type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    batch = [
        (ARCHIVE, args.base_archive_digest, args.live_archive_digest, repaired_archive),
        (LADDER, BASE_LADDER, LIVE_LADDER, repaired_ladder),
        (REPLAY, BASE_REPLAY, LIVE_REPLAY, repaired_replay),
    ]
    planned = []
    for path, base_digest, live_digest, repair in batch:
        base = verified_text(args.source / path, base_digest)
        live = verified_text(path, live_digest)
        final = repair(base, live)
        print(path, sha256(final.encode()).hexdigest())
        planned.append((path, live, final))
    for path, live_digest, fixed_digest in CATALOG_CHANGES:
        live = verified_text(path, live_digest)
        final = verified_text(args.catalog_source / path, fixed_digest)
        print(path, fixed_digest)
        planned.append((path, live, final))
    if args.apply:
        generated = Path(__file__).resolve().parent / "🗑️generated"
        with TemporaryDirectory(prefix="source-coherence-", dir=generated) as scratch:
            staged = []
            for index, (path, _, final) in enumerate(planned):
                replacement = Path(scratch) / str(index)
                replacement.write_bytes(final.encode())
                replacement.chmod(S_IMODE(path.stat().st_mode))
                staged.append((replacement, path))
            if any(path.read_bytes() != live.encode() for path, live, _ in planned):
                raise ValueError("Shared source changed during planning")
            for replacement, path in staged:
                replacement.replace(path)


if __name__ == "__main__":
    main()
