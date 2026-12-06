"""Independent re-derivation of `repo remote-cache status --text`: reads {"catalogue": path, "language": "en"|"de", "status": {...}|null, "warn": percent} from standard input and prints the lines, from the message catalogue alone (no code of the TypeScript renderer)."""
import json, math, re, sys


def rnd(value):
    return math.floor(value + 0.5)


def num(value):
    return str(int(value)) if float(value).is_integer() else repr(value)


def size(count):
    if count < 1024:
        return "%d B" % count
    units = ["KiB", "MiB", "GiB", "TiB"]
    value, index = count, -1
    while True:
        value /= 1024
        index += 1
        if not (value >= 1024 and index < len(units) - 1):
            break
    return "%.2f %s" % (value, units[index])


def main():
    request = json.load(sys.stdin)
    messages = json.load(open(request["catalogue"], encoding="utf8"))["messages"]
    language, status = request["language"], request["status"]

    def say(key, **fields):
        return re.sub(r"\{([a-z]+)\}", lambda m: str(fields[m.group(1)]), messages[key][language])

    capacity = (status or {}).get("casCapacity")
    lines = []
    if capacity:
        free, reserve = capacity["freeBytes"], capacity["reserveBytes"]
        lines.append(say("status.text.cas-short" if free < reserve else "status.text.cas-room",
                         free=size(free), reserve=size(reserve), margin=size(abs(free-reserve))))
    row = None if status is None else status.get("retained")
    if row is None:
        print(json.dumps(lines + [say("status.text.none")], ensure_ascii=False))
        return
    share = None if row["presentShare"] is None else rnd(row["presentShare"] * 1000) / 10
    reasons = ", ".join("%s %d" % (name, count) for name, count in row["drops"].items() if count > 0) or say("status.text.nothing")
    age = "-" if row["medianAgeMilliseconds"] is None else num(rnd(row["medianAgeMilliseconds"] / 360000) / 10) + " h"
    lines += [
        say("status.text.puts", hours=rnd(row["windowSeconds"] / 3600), puts=row["puts"], bytes=size(row["putBytes"]), present=row["present"], share="-" if share is None else num(share)),
        say("status.text.drops", reasons=reasons, age=age),
        say("status.text.funded", funded="-" if row["fundedHours"] is None else num(rnd(row["fundedHours"] * 10) / 10), target=row["targetHours"], rate=size(row["bytesPerHour"]), need=size(row["needBytes"]), bound="-" if row["boundBytes"] is None else size(row["boundBytes"])),
    ]
    shared = (status.get("blobs") or {}).get("heldSharedBytes")
    if shared is not None:
        lines.append(say("status.text.shared", bytes=size(shared)))
    if share is not None and share < request["warn"]:
        lines.append(say("status.text.warn", share=num(share), threshold=request["warn"]))
    print(json.dumps(lines, ensure_ascii=False))


main()
