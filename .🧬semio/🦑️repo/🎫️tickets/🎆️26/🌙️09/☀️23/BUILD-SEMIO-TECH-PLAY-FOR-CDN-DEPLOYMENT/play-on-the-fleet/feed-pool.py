"""🥣 Feeds play's pieces into remote-exec's common pool (pool-worker.py takes them, with its own limits) in the right order: a piece enters when what it needs is green, when its lead has run long enough, and while fewer than <open> of ours for the same machines lie untaken; a piece that met a compile error is not repeated, nor is any piece that needs the crate that broke; one that was cut without a compile error enters again, three times at most. Reads everything anew each time, so it can be ended and started at any moment.
Usage: python3 -I feed-pool.py <pieces.jsonl> <folder of the pool> [--open=6] [--minutes=480] [--once] [--dry-run]
A piece is a line of the pool plus "crates"?: all own crates it builds, "needs"?: id that must be green, "behind"?: [id, seconds since that one really began]."""
import collections, json, os, re, sys, time

TRIES, OURS = 3, ("crates", "needs", "behind")


def rows(path):
    return [json.loads(line) for line in open(path, encoding="utf8") if line.strip()] if os.path.exists(path) else []


def verdict(result, returned):
    """⚖️ What one finished run says about its piece: green, empty (nothing came back), red (its own code), or cut."""
    if result.get("exit") == 0:
        return "green" if returned else "empty"
    return "red" if any(text.startswith(("error[E", "error: could not compile", "error: couldn't")) for text, _ in result.get("red") or []) else "cut"


def broken_crates(result):
    return {name for text, _ in result.get("red") or [] for name in re.findall(r"could not compile `([^`]+)`", text)}


def choose(pieces, tries, now, most):
    """🧭 The pieces to add now, with the number of the try. tries: [{piece, state: lying|taken|aside|green|empty|red|cut, since, broken}]."""
    of = collections.defaultdict(list)
    for one in tries:
        of[one["piece"]].append(one)
    is_green = lambda key: any(one["state"] == "green" for one in of[key])
    broken = {name for one in tries for name in one["broken"]}
    whom = {piece["id"]: tuple(piece.get("only", ())) for piece in pieces}
    lying, given = collections.Counter(whom[one["piece"]] for one in tries if one["state"] in ("lying", "aside")), []
    for piece in pieces:
        mine, lead = of[piece["id"]], piece.get("behind")
        if lying[whom[piece["id"]]] >= most:
            continue
        if any(one["state"] != "cut" for one in mine) or len(mine) >= TRIES or broken & set(piece.get("crates", ())):
            continue
        if piece.get("needs") and not is_green(piece["needs"]):
            continue
        if lead and not is_green(lead[0]) and not any(one["since"] and now - one["since"] >= lead[1] for one in of[lead[0]]):
            continue
        lying[whom[piece["id"]]] += 1
        given.append((piece, len(mine) + 1))
    return given


def started(folder, steps):
    """⏱️ When the newest try really began on its machine; None while it only waits there for room."""
    tries = [row for row in steps if row["state"] == "taken"]
    if not tries or steps[-1]["state"] == "back":
        return None
    machine = tries[-1]["by"]
    path = os.path.join(folder, f"queue-{machine}-{tries[-1]['id']}@{machine[3:]}.{len(tries)}.log")
    text = open(path, encoding="utf8", errors="replace").read() if os.path.exists(path) else ""
    began = re.search(r"^(\S+) job ", text, re.M)
    return time.mktime(time.strptime(began[1], "%Y-%m-%dT%H:%M:%S")) if began else None


def read(pieces, folder):
    """📖 Where each of our lines in the pool stands."""
    known, taken, tries = {piece["id"] for piece in pieces}, collections.defaultdict(list), []
    for row in rows(os.path.join(folder, "pool-taken.jsonl")):
        taken[row["id"]].append(row)
    for line in rows(os.path.join(folder, "pool.jsonl")):
        piece = re.sub(r"-r\d+$", "", line["id"])
        if piece not in known:
            continue
        steps = taken[line["id"]]
        last, since = steps[-1] if steps else None, started(folder, steps)
        one = {"piece": piece, "state": "lying" if not last or last["state"] == "back" else "taken", "since": since, "broken": set(), "last": last}
        if last and last["state"] == "done":
            result = next(row for row in rows(os.path.join(folder, f"queue-{last['by']}.results.jsonl")) if row["id"] == last["job"])
            out = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(folder))), last["job"] + "-out")
            one["state"] = verdict(result, any(files for _, _, files in os.walk(out)))
            one["broken"] = broken_crates(result) if one["state"] == "red" else set()
        if last and last["by"] == "laid-aside":
            one["state"] = "aside"
        tries.append(one)
    return tries


def main():
    plain = [word for word in sys.argv[1:] if not word.startswith("--")]
    options = dict(word[2:].partition("=")[::2] for word in sys.argv[1:] if word.startswith("--"))
    end, told = time.time() + 60 * float(options.get("minutes", 480)), {}
    while time.time() < end:
        pieces = rows(plain[0])
        tries = read(pieces, plain[1])
        for one in tries:
            last = one["last"] or {}
            now = (one["state"], last.get("by"), last.get("seconds"), *sorted(one["broken"]))
            key = (one["piece"], sum(other["piece"] == one["piece"] for other in tries[: tries.index(one)]))
            if told.get(key) != now:
                told[key] = now
                print(time.strftime("%T"), one["piece"], *[word for word in now if word is not None], file=sys.stderr, flush=True)
        for piece, number in choose(pieces, tries, time.time(), int(options.get("open", 6))):
            line = {key: value for key, value in piece.items() if key not in OURS}
            line["id"] += f"-r{number}" if number > 1 else ""
            if "dry-run" not in options:
                with open(os.path.join(plain[1], "pool.jsonl"), "a", encoding="utf8") as file:
                    file.write(json.dumps(line, ensure_ascii=False) + "\n")
            print(time.strftime("%T"), "into the pool:", line["id"], file=sys.stderr, flush=True)
        if "once" in options or len({one["piece"] for one in tries if one["state"] == "green"}) == len(pieces):
            break
        time.sleep(10)


if __name__ == "__main__":
    main()
