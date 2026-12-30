"""🩻️ Read-only look for cut-off blobs in the content store: compares the sizes that cache-server entries name with `stat`, then hashes the mismatches and a random sample.

Usage: python3 -I cut-off-blobs.py <cas root> <cache-server index root/main>. Writes nothing and removes nothing."""
import hashlib
import json
import os
import random
import struct
import sys
import time
import zlib

CAS, INDEX = sys.argv[1], sys.argv[2]
OBJECTS = os.path.join(CAS, "v1", "o")
BEGAN = time.monotonic()
JUDGE_UNTIL, STOP_AT = BEGAN + 12 * 60, BEGAN + 15 * 60
EMPTY = hashlib.sha256(b"").hexdigest()


class Pace:
    def __init__(self, per_second):
        self.step, self.next = 1.0 / per_second, time.monotonic()

    def __call__(self):
        self.next = max(self.next + self.step, time.monotonic() - 0.05)
        wait = self.next - time.monotonic()
        if wait > 0:
            time.sleep(wait)


read_pace, stat_pace = Pace(200), Pace(400)
counts = dict.fromkeys(["entries_read", "entries_unreadable", "trees_read", "digests_named", "raw_size_equal", "raw_size_differs", "packed_header_equal", "packed_header_differs", "absent", "two_sizes_named"], 0)
seen, mismatches, packed_seen = {}, [], []


def small(path, limit=16 << 20):
    read_pace()
    with open(path, "rb") as handle:
        return handle.read(limit)


def paths(digest):
    raw = os.path.join(OBJECTS, digest[:2], digest[2:])
    return raw, raw + ".z"


def look(path):
    stat_pace()
    try:
        return os.stat(path)
    except FileNotFoundError:
        return None


def judge(digest, size, source):
    if digest == EMPTY or len(digest) != 64:
        return
    counts["digests_named"] += 1
    if digest in seen:
        if seen[digest] != size:
            counts["two_sizes_named"] += 1
        return
    seen[digest] = size
    raw, packed = paths(digest)
    found = look(raw)
    if found is not None:
        if found.st_size == size:
            counts["raw_size_equal"] += 1
        else:
            counts["raw_size_differs"] += 1
            mismatches.append((digest, size, found.st_size, "raw", source))
        return
    try:
        header = small(packed, 12)
    except FileNotFoundError:
        counts["absent"] += 1
        return
    declared = struct.unpack("<Q", header[4:12])[0] if len(header) == 12 and header[:4] == b"SCZ1" else -1
    if declared == size:
        counts["packed_header_equal"] += 1
        packed_seen.append(digest)
    else:
        counts["packed_header_differs"] += 1
        mismatches.append((digest, size, declared, "packed", source))


def varint(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        value |= (byte & 0x7F) << shift
        at += 1
        if byte < 128:
            return value, at
        shift += 7


def fields(data):
    at = 0
    while at < len(data):
        tag, at = varint(data, at)
        wire = tag & 7
        if wire == 0:
            value, at = varint(data, at)
        elif wire == 2:
            length, at = varint(data, at)
            if length > len(data) - at:
                raise ValueError("cut field")
            value, at = data[at : at + length], at + length
        elif wire in (1, 5):
            length = 8 if wire == 1 else 4
            value, at = data[at : at + length], at + length
        else:
            raise ValueError("wire type")
        yield tag >> 3, value


def digest_of(data):
    found, size = "", 0
    for number, value in fields(data):
        if number == 1:
            found = value.decode("ascii")
        elif number == 2:
            size = value
    return found, size


def action(data):
    """ActionResult: output_files=2 (digest=2, contents=5), output_directories=3 (tree_digest=3), stdout_digest=6, stderr_digest=8."""
    files, trees = [], []
    for number, value in fields(data):
        if number == 2:
            parts = dict(fields(value))
            if 2 in parts and 5 not in parts:
                files.append(digest_of(parts[2]))
        elif number == 3:
            parts = dict(fields(value))
            if 3 in parts:
                trees.append(digest_of(parts[3]))
        elif number in (6, 8):
            files.append(digest_of(value))
    return files, trees


def tree_files(data):
    """Tree: root=1, children=2; Directory: files=1 (FileNode digest=2)."""
    for number, value in fields(data):
        if number in (1, 2):
            for kind, node in fields(value):
                if kind == 1:
                    parts = dict(fields(node))
                    if 2 in parts:
                        yield digest_of(parts[2])


read_trees = set()


def entry(path, kind):
    try:
        data = small(path)
        if data[:1] == b"{":
            row = json.loads(data)
            files, trees = [(row["hash"], row["size"])], []
        elif kind == "ac":
            files, trees = action(data)
        else:
            counts["entries_unreadable"] += 1
            return
        counts["entries_read"] += 1
    except (OSError, ValueError, IndexError, KeyError, TypeError, UnicodeDecodeError):
        counts["entries_unreadable"] += 1
        return
    for digest, size in files:
        judge(digest, size, path)
    for digest, size in trees:
        judge(digest, size, path)
        if digest in read_trees:
            continue
        read_trees.add(digest)
        raw, packed = paths(digest)
        try:
            if look(raw) is not None:
                body = small(raw)
            else:
                body = zlib.decompressobj(-15).decompress(small(packed)[12:], 16 << 20)
            for found, length in list(tree_files(body)):
                judge(found, length, "tree " + digest)
            counts["trees_read"] += 1
        except (OSError, ValueError, IndexError, KeyError, UnicodeDecodeError, zlib.error):
            pass


def listed(path):
    try:
        with os.scandir(path) as rows:
            return sorted(row.name for row in rows)
    except (FileNotFoundError, NotADirectoryError):
        return []


shards = [(kind, shard) for kind in ("ac", "nx") for shard in listed(os.path.join(INDEX, kind))]
random.shuffle(shards)
shards.sort(key=lambda row: row[0] != "nx")
done_shards, total_entries_listed, reported = 0, 0, BEGAN
for kind, shard in shards:
    if time.monotonic() >= JUDGE_UNTIL:
        break
    folder = os.path.join(INDEX, kind, shard)
    names = listed(folder)
    total_entries_listed += len(names)
    for name in names:
        if time.monotonic() >= JUDGE_UNTIL:
            break
        entry(os.path.join(folder, name), kind)
        if time.monotonic() - reported > 60:
            reported = time.monotonic()
            print(f"... {int(reported - BEGAN)} s: {counts['entries_read']} entries, {len(seen)} blobs named, {len(mismatches)} mismatches", flush=True)
    else:
        done_shards += 1
judged_seconds = int(time.monotonic() - BEGAN)


def hashed(digest):
    """Returns (verdict, content length): `sound`, `corrupt`, `absent` or `out-of-time`. Reads in 1 MB pieces."""
    raw, packed = paths(digest)
    total, length = hashlib.sha256(), 0
    for path in (raw, packed):
        try:
            read_pace()
            with open(path, "rb") as handle:
                inflate = None
                if path == packed:
                    handle.seek(12)
                    inflate = zlib.decompressobj(-15)
                while True:
                    if time.monotonic() >= STOP_AT:
                        return "out-of-time", length
                    piece = handle.read(1 << 20)
                    if not piece:
                        break
                    if inflate is not None:
                        try:
                            piece = inflate.decompress(piece)
                        except zlib.error:
                            return "corrupt", length
                    total.update(piece)
                    length += len(piece)
                if inflate is not None:
                    tail = inflate.flush()
                    total.update(tail)
                    length += len(tail)
                    if not inflate.eof:
                        return "corrupt", length
        except FileNotFoundError:
            continue
        return ("sound" if total.hexdigest() == digest else "corrupt"), length
    return "absent", 0


mismatch_verdicts = {}
for index, (digest, *_rest) in enumerate(mismatches):
    if time.monotonic() >= STOP_AT:
        break
    mismatch_verdicts[digest] = hashed(digest)

sample, sample_counts = [], dict.fromkeys(["raw_sound", "raw_corrupt", "packed_sound", "packed_corrupt", "absent", "out-of-time"], 0)
corrupt_sample = []
object_shards = listed(OBJECTS)
random.shuffle(object_shards)
for shard in object_shards:
    if len(sample) >= 300 or time.monotonic() >= STOP_AT:
        break
    names = listed(os.path.join(OBJECTS, shard))
    random.shuffle(names)
    taken = 0
    for name in names:
        if taken >= 2 or len(sample) >= 300:
            break
        path = os.path.join(OBJECTS, shard, name)
        found = look(path)
        if found is None:
            continue
        form, size = "raw", found.st_size
        if name.endswith(".z"):
            try:
                header = small(path, 12)
            except FileNotFoundError:
                continue
            form, size = "packed", struct.unpack("<Q", header[4:12])[0] if len(header) == 12 else 0
        if size >= 1_000_000:
            continue
        taken += 1
        sample.append((shard + name.removesuffix(".z"), form))
for digest, form in sample:
    if time.monotonic() >= STOP_AT:
        sample_counts["out-of-time"] += 1
        continue
    verdict, _length = hashed(digest)
    key = verdict if verdict in ("absent", "out-of-time") else form + "_" + verdict
    sample_counts[key] += 1
    if verdict == "corrupt":
        corrupt_sample.append(digest)

try:
    with open(os.path.join(CAS, "v1", "census.json"), "rb") as handle:
        census = json.load(handle)
except (OSError, ValueError):
    census = {}
judged = counts["raw_size_equal"] + counts["raw_size_differs"] + counts["packed_header_equal"] + counts["packed_header_differs"]
print(json.dumps({
    "seconds_judging": judged_seconds,
    "seconds_total": int(time.monotonic() - BEGAN),
    "index_shards_done": done_shards,
    "index_shards_total": len(shards),
    "blobs_named_distinct": len(seen),
    "blobs_compared": judged,
    "blobs_compared_raw_by_stat": counts["raw_size_equal"] + counts["raw_size_differs"],
    "blobs_compared_packed_by_header_only": counts["packed_header_equal"] + counts["packed_header_differs"],
    "census_objects": census.get("objects"),
    "census_bytes": census.get("bytes"),
    "census_objects_not_compared": census["objects"] - judged if "objects" in census else None,
    **counts,
    "mismatches": len(mismatches),
    "mismatches_hashed": len(mismatch_verdicts),
    "sample": len(sample),
    **{"sample_" + key: value for key, value in sample_counts.items()},
}, indent=1))
for digest, named, held, form, source in mismatches[:20]:
    verdict, length = mismatch_verdicts.get(digest, ("not hashed", None))
    print(f"mismatch {digest} {form} named={named} held={held} hashed={verdict} content={length} by={source}")
for digest in corrupt_sample[:20]:
    print("corrupt in sample", digest)
