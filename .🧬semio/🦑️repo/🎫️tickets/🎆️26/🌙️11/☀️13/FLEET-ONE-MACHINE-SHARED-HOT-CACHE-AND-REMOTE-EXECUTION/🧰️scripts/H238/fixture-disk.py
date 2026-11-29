import json, sys
D = sys.argv[1]
GiB = 2**30
NOW = 1795939400000
real = json.load(open('/Users/Shared/semio-store/v1/origins/g1-m02/partitions.json'))
keep = [p for p in real['partitions'] if p['name'] in ('r', 'p', 'root/.🧬semio', 't')]
for p in keep: p['top'] = p['top'][:3]
def rec(free, total=228 * GiB, age=0, parts=None):
    return {"atMs": NOW - age * 1000, "partitions": parts if parts is not None else [], "volume": {"freeBytes": free, "totalBytes": total}}
def disk(age, free, total, images, tickets, largest): return {"ageSeconds": age, "freeBytes": free, "totalBytes": total, "imagesBytes": images, "ticketOutputBytes": tickets, "largest": largest}
by = {p['name']: p for p in keep}
ticket = by['root/.🧬semio']['top'][0]['allocatedBytes']
cases = [
 {"name": "the published record of a worker with a full disk (g1-m02, trimmed to four partitions)", "nowMs": real['atMs'] + 240000,
  "record": {"atMs": real['atMs'], "partitions": keep, "volume": real['volume']},
  "disk": disk(240, real['volume']['freeBytes'], real['volume']['totalBytes'], sum(t['allocatedBytes'] for p in keep for t in p['top'] if t['path'] == 'fixed.dmg'), ticket, {"name": "r", "bytes": by['r']['allocatedBytes']}), "level": "critical"},
 {"name": "no record", "nowMs": NOW, "record": None, "disk": None, "level": "unknown"},
 {"name": "record without volume", "nowMs": NOW, "record": {"atMs": NOW, "partitions": []}, "disk": None, "level": "unknown"},
 {"name": "free exactly at the low limit is fine", "nowMs": NOW, "record": rec(24 * GiB), "disk": disk(0, 24 * GiB, 228 * GiB, 0, 0, None), "level": "ok"},
 {"name": "one byte below the low limit", "nowMs": NOW, "record": rec(24 * GiB - 1), "disk": disk(0, 24 * GiB - 1, 228 * GiB, 0, 0, None), "level": "low"},
 {"name": "free exactly at the critical limit is only low", "nowMs": NOW, "record": rec(8 * GiB), "disk": disk(0, 8 * GiB, 228 * GiB, 0, 0, None), "level": "low"},
 {"name": "one byte below the critical limit", "nowMs": NOW, "record": rec(8 * GiB - 1), "disk": disk(0, 8 * GiB - 1, 228 * GiB, 0, 0, None), "level": "critical"},
 {"name": "a reading exactly at the stale age is judged", "nowMs": NOW, "record": rec(GiB, age=1800), "disk": disk(1800, GiB, 228 * GiB, 0, 0, None), "level": "critical"},
 {"name": "a reading one second older than the stale age is not judged", "nowMs": NOW, "record": rec(GiB, age=1801), "disk": disk(1801, GiB, 228 * GiB, 0, 0, None), "level": "stale"},
 {"name": "images and ticket output are counted, other generated folders and garbage rows are not", "nowMs": NOW, "record": rec(10 * GiB, parts=[
   {"name": "r", "allocatedBytes": 96 * GiB, "top": [{"path": "fixed.dmg", "allocatedBytes": 96 * GiB}, {"path": "m/x", "allocatedBytes": 5}]},
   {"name": "p", "allocatedBytes": 31 * GiB, "top": [{"path": "fixed.dir", "allocatedBytes": 31 * GiB}]},
   {"name": "root/.🧬semio", "allocatedBytes": 3 * GiB, "top": [{"path": "🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/T/🗑️generated", "allocatedBytes": 2 * GiB}, {"path": "🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/U/🗑generated", "allocatedBytes": GiB // 2}, {"path": "🦑️repo/notes", "allocatedBytes": 99}]},
   {"name": "cache/scratch", "allocatedBytes": GiB, "top": [{"path": "a/🗑️generated", "allocatedBytes": GiB}]},
   "garbage", {"name": "q", "allocatedBytes": -5, "top": "nothing"}]),
  "disk": disk(0, 10 * GiB, 228 * GiB, 127 * GiB, 2 * GiB + GiB // 2, {"name": "r", "bytes": 96 * GiB}), "level": "low"},
]
json.dump({"version": 1, "cases": cases}, open(D + "/🧫️fixtures/🔣️.json", "w", encoding="utf8"), ensure_ascii=False, indent=1)
open(D + "/🧫️fixtures/🔣️.json", "a").write("\n")
