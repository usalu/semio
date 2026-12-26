"""📈️ Shows when a worker had memory for a request, from the metric rings in the fleet store: python3 fleet-memory.py <MB> <hours back> [worker …]. A request fits while the available memory stays above the floor of 3,276 MB plus the request; per worker the largest room held over 1, 5 and 15 minutes, and the stretches with room."""
import glob, os, struct, sys, time

NEED, HOURS, NAMED = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3:]
FLOOR, ROOT = 3276, "/Volumes/semio-store/v1/origins"


def samples(path, wanted):
    data = open(path, "rb").read()
    _, _, step, slots, _, names, stride, base = struct.unpack_from("<IIIIIIII", data, 0)
    series = data[64 : 64 + names].decode("utf8").split("\n")
    if wanted not in series:
        return step, []
    place, found = series.index(wanted), []
    for slot in range(slots):
        at = base + slot * stride
        if at + stride > len(data):
            break
        stamp = struct.unpack_from("<Q", data, at)[0]
        count, low, high, total, last = struct.unpack_from("<Idddd", data, at + 8 + place * 36)
        if stamp and count:
            found.append((stamp / 1000, low, high, total / count))
    return step, sorted(found)


def main():
    if "--names" in NAMED:
        data = open(f"{ROOT}/g1-m02/metrics/t1.ring", "rb").read()
        print(data[64 : 64 + struct.unpack_from("<I", data, 20)[0]].decode("utf8"))
        return
    since = time.time() - HOURS * 3600
    for worker in NAMED or sorted(os.path.basename(os.path.dirname(path)) for path in glob.glob(f"{ROOT}/*/metrics")):
        rings = [samples(path, "host.memory.available") for path in sorted(glob.glob(f"{ROOT}/{worker}/metrics/t*.ring"))]
        rings = [(step, [entry for entry in found if entry[0] >= since]) for step, found in rings]
        rings = [(step, found) for step, found in rings if found and found[0][0] <= since + 3 * step / 1000 + 120]
        if not rings:
            print(f"{worker:10} no samples over the whole time")
            continue
        step, found = min(rings, key=lambda ring: ring[0])
        scale = 1 if max(entry[2] for entry in found) < 10_000_000 else 1048576
        low, seconds = [(stamp, least / scale - FLOOR) for stamp, least, _, _ in found], step / 1000
        held = []
        for minutes in (1, 5, 15):
            width = max(1, round(minutes * 60 / seconds))
            best = max(((min(room for _, room in low[at : at + width]), low[at][0]) for at in range(max(1, len(low) - width + 1))), default=(0, 0))
            held.append(f"{minutes} min {best[0]:6.0f} MB at {time.strftime('%H:%M', time.localtime(best[1]))}")
        stretches, start = [], None
        for stamp, room in low + [(low[-1][0] + seconds, -1)]:
            if room >= NEED and start is None:
                start = stamp
            elif room < NEED and start is not None:
                stretches.append((stamp - start, start))
                start = None
        shown = ", ".join(f"{time.strftime('%H:%M', time.localtime(begin))} for {length / 60:.0f} min" for length, begin in sorted(stretches, reverse=True)[:3])
        print(f"{worker:10} step {seconds:4.0f} s | {' | '.join(held)} | {NEED} MB: {shown or 'never'}")


main()
