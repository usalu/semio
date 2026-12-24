"""🧾️ Which live files differ from what attempt 70 compiled, and with what content each is restored. usage: python3 -I attempt70-plan.py OUT.json [ROOT]
ROOT is the tree whose contents are judged (default the live tree); which files changed is always read from the live tree.
Compiled files: size and BLAKE3 from the lane's Cargo dep-info. Others: the newest version published before the cut-off. Reads only."""
import datetime, glob, hashlib, importlib.util, json, os, pathlib, struct, sys

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("frozen", HERE / "frozen-build.py")
frozen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(frozen)
LIVE = frozen.LIVE
LANE = pathlib.Path.home() / ".l/3f08/x/p-16c1dec9/m/u/l/p98b9ae"
START = datetime.datetime(2026, 12, 22, 17, 33).timestamp()
CUT = datetime.datetime(2026, 12, 22, 17, 35).timestamp()
SKIPPED = {".git", ".cache", ".nx", ".🧬semio", "node_modules", "target", "🗑️generated", ".venv", ".claude"}
LOCKS = {"Cargo.lock", "🌎️hub/Cargo.lock"}
IV = (0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19)
ORDER = [list(range(16))]
for _ in range(6):
    ORDER.append([ORDER[-1][i] for i in (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)])
MIX = ((0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15), (0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14))


def compress(cv, words, counter, length, flags):
    v = [*cv, *IV[:4], counter & 0xFFFFFFFF, counter >> 32, length, flags]
    for order in ORDER:
        for g, (a, b, c, d) in enumerate(MIX):
            x, y, va, vb, vc, vd = words[order[2 * g]], words[order[2 * g + 1]], v[a], v[b], v[c], v[d]
            va = (va + vb + x) & 0xFFFFFFFF
            vd ^= va
            vd = ((vd >> 16) | (vd << 16)) & 0xFFFFFFFF
            vc = (vc + vd) & 0xFFFFFFFF
            vb ^= vc
            vb = ((vb >> 12) | (vb << 20)) & 0xFFFFFFFF
            va = (va + vb + y) & 0xFFFFFFFF
            vd ^= va
            vd = ((vd >> 8) | (vd << 24)) & 0xFFFFFFFF
            vc = (vc + vd) & 0xFFFFFFFF
            vb ^= vc
            vb = ((vb >> 7) | (vb << 25)) & 0xFFFFFFFF
            v[a], v[b], v[c], v[d] = va, vb, vc, vd
    return [v[i] ^ v[i + 8] for i in range(8)]


def blake3(data):
    stack, chunks = [], max(1, (len(data) + 1023) // 1024)
    for index in range(chunks):
        chunk = data[1024 * index:1024 * (index + 1)]
        blocks = max(1, (len(chunk) + 63) // 64)
        cv = list(IV)
        for b in range(blocks):
            block = chunk[64 * b:64 * (b + 1)]
            flags = (1 if b == 0 else 0) | (2 if b == blocks - 1 else 0) | (8 if chunks == 1 and b == blocks - 1 else 0)
            last = (list(cv), struct.unpack("<16I", block.ljust(64, b"\0")), index, len(block), flags)
            cv = compress(*last)
        if index < chunks - 1:
            total = index + 1
            while total & 1 == 0:
                cv = compress(IV, stack.pop() + cv, 0, 64, 4)
                total >>= 1
            stack.append(cv)
    while stack:
        cv = compress(IV, stack.pop() + cv, 0, 64, 4 | (0 if stack else 8))
    return "blake3=" + struct.pack("<8I", *cv).hex()


def records():
    """rel -> (size, digest) as the newest unit that read the file recorded it."""
    found, prefix = {}, str(LIVE) + "/"
    for dep in sorted(glob.glob(str(LANE) + "/**/fingerprint/dep-*", recursive=True), key=os.path.getmtime):
        b = pathlib.Path(dep).read_bytes()
        count, at = struct.unpack_from("<I", b, 6)[0], 10
        for _ in range(count):
            length = struct.unpack_from("<I", b, at + 1)[0]
            path = os.path.normpath(b[at + 5:at + 5 + length].decode())
            at += 5 + length
            if b[5]:
                present, at = b[at], at + 1
                if present:
                    size, digits = struct.unpack_from("<QI", b, at)
                    digest, at = b[at + 12:at + 12 + digits].decode(), at + 12 + digits
                    if path.startswith(prefix):
                        rel = path[len(prefix):]
                        if rel.startswith(".cache/w/"):
                            rel = rel.split("/", 3)[3]
                        if not rel.startswith(".cache/"):
                            found[rel] = (size, digest)
    return found


def changed():
    def walk(folder):
        with os.scandir(folder) as entries:
            for entry in entries:
                if entry.is_dir(follow_symlinks=False):
                    if entry.name not in SKIPPED:
                        yield from walk(entry.path)
                elif entry.is_file(follow_symlinks=False) and entry.stat().st_ctime >= START:
                    yield os.path.relpath(entry.path, LIVE)
    return set(walk(str(LIVE)))


def main(out, root=LIVE):
    recorded, fresh = records(), changed()
    gone = {rel for rel in recorded if not (root / rel).is_file()}
    rows = frozen.history(fresh | gone)
    plan = {"restore": {}, "remove": [], "unresolved": [], "unpublished": [], "added": sorted(gone), "kept": 0}
    for rel in sorted((fresh | gone) - LOCKS):
        data = (root / rel).read_bytes() if (root / rel).is_file() else None
        history, record = rows.get(rel, []), recorded.get(rel)
        want = None
        if record:
            size, digest = record
            if data is not None and len(data) == size and blake3(data) == digest:
                plan["kept"] += 1
                continue
            for row in reversed(history):
                if row["operation"] == "put" and row.get("bytes", size) == size:
                    content = frozen.blob(row["sha256"])
                    if content is not None and len(content) == size and blake3(content) == digest:
                        want = row["sha256"]
                        break
            if want is None:
                plan["unresolved"].append(rel)
                continue
        else:
            before = [row for row in history if int(row["hlc"].split("-")[0]) / 1000 < CUT]
            if not history:
                plan["unpublished"].append(rel)
                continue
            if not before or before[-1]["operation"] != "put":
                plan["remove"].append(rel)
                continue
            want = before[-1]["sha256"]
            if data is not None and hashlib.sha256(data).hexdigest() == want:
                plan["kept"] += 1
                continue
            if frozen.blob(want) is None:
                plan["unresolved"].append(rel)
                continue
        plan["restore"][rel] = want
    pathlib.Path(out).write_text(json.dumps(plan, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"recorded {len(recorded)}, changed since {len(fresh)}, kept {plan['kept']}, restore {len(plan['restore'])}, remove {len(plan['remove'])}, unresolved {len(plan['unresolved'])}, unpublished {len(plan['unpublished'])}, compiled files now absent {len(gone)}")


if __name__ == "__main__":
    main(sys.argv[1], *map(pathlib.Path, sys.argv[2:3]))
