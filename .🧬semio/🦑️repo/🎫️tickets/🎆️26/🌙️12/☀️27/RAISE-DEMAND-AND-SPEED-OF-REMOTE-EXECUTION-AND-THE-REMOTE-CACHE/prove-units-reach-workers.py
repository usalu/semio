"""🛰️ The real proof after landing room-is-judged-at-the-units-size-stage, on the hub.

1. Compiles one small library of the fleet code with sending allowed and a fresh `--cfg`, so that unit (and only it) is
   new to every cache; nothing is cleared. `--cfg` is not part of the profile key (`unitProfileIdentityV1` reads only
   codegen options, the target, `--test`, the emit kinds and the crate types), so the unit keeps its measured peak and
   declares that plus 25 %. Before each compile it waits up to 10 minutes until an open worker has room for that figure;
   a run whose unit turns out to have had no measurement under its own profile is not counted. Up to --attempts crates,
   until one unit went to a worker and came back. The evidence is the hub's own: `x/offload.jsonl` of the unit cache,
   `.cache/f/offload-counters/waits/<day>.jsonl` and the recorded compile time at home. It removes nothing: each attempt
   leaves one unit in the unit cache and the fleet cache (the key is printed) and that crate's `--cfg` build in the
   shared store, which the next ordinary build replaces.
2. Watches `unit-waits.json` of every other origin of the fleet store for --minutes: the units that waited and ran on a
   worker since each origin's first publication after the start (published every 5 minutes; only units offered with a
   wait are counted there). Run it once with `--skip-proof` in the 15 minutes BEFORE the landing: that count is kept in
   `units-before.json` beside this script and named by the later run.

Exit 0: both shown. 1: no proof unit reached a worker. 2: no other machine sent a unit: the landing goes back. 3: could
not measure (no room for 10 minutes, no publications, or zero units before the landing as well).
Before the landing, the same unit in the same words: `--skip-watch --attempts 1 --crate NAME` (compiles that one crate).
Its compile goes only through the hub's slot (`repo cargo` on live never beside it): start the script itself outside the
slot; it waits for a worker with room and counts there, and takes the slot (`hub-slot.py <--session>`) for the compile
alone.
Usage: python3 -I prove-units-reach-workers.py [--session NAME] [--dry-run] [--crate NAME] [--attempts 3] [--minutes 15] [--skip-proof] [--skip-watch]"""
import argparse, glob, json, os, re, subprocess, sys, time

ap = argparse.ArgumentParser()
ap.add_argument("--dry-run", action="store_true")
ap.add_argument("--session", default="remote-cache-exec", help="the name under which the compile takes the hub's slot")
ap.add_argument("--crate")
ap.add_argument("--attempts", type=int, default=3)
ap.add_argument("--minutes", type=float, default=15)
ap.add_argument("--skip-proof", action="store_true")
ap.add_argument("--skip-watch", action="store_true")
ap.add_argument("--even-without-room", action="store_true", help="only for the run BEFORE the landing: compile although no open worker has room, so that the program's own reason is recorded")
ap.add_argument("--root", default=os.path.expanduser("~/Documents/semio"))
ap.add_argument("--unit-cache", default=None)
ap.add_argument("--store", default="/Users/Shared/semio-store")
ap.add_argument("--own", default="g1-server")
a = ap.parse_args()
ROOT = a.root
CACHE = a.unit_cache or os.path.join(ROOT, ".cache/b/r/m/u")
FLEET = os.path.join(ROOT, "🧰️framework/🛍️products/🦑️repo")


def say(*words):
    print(time.strftime("%H:%M:%S"), *words, flush=True)


def read(path):
    try:
        with open(path, encoding="utf8", errors="replace") as handle:
            return handle.read()
    except OSError:
        return ""


def rows(path, since, crate):
    found = []
    for line in read(path).splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("atMs", 0) >= since and row.get("crate") == crate:
            found.append(row)
    return found


def declared(megabytes):
    return min(16384, max(64, -(-int(megabytes) * 125 // 100)))


def peak_files(crate):
    """Per evidence file of the crate (one per profile): when it was written and the peak it holds for one codegen thread."""
    found = {}
    for path in glob.glob(os.path.join(CACHE, "c", "*" + crate + ".peak")):
        if re.fullmatch(r"(?:[0-9a-f]{10}_)?" + re.escape(crate) + r"\.peak", os.path.basename(path)):
            try:
                samples = json.loads(read(path))
                found[path] = (os.stat(path).st_mtime_ns, samples.get("1", max(samples.values())))
            except (ValueError, AttributeError, OSError):
                pass
    return found


def room(megabytes):
    """Free action slots of open workers for a unit of this size, asked of the scheduler as the program asks; None when it does not answer."""
    code = ('const m=await import(process.argv[1]);console.log(JSON.stringify(await m.fleetIdleSlotsV1('
            '{...process.env,SEMIO_WORKSPACE_ROOT:process.argv[2]},{peakMegabytes:Number(process.argv[3])})))')
    module = os.path.join(FLEET, "🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts")
    environment = {**os.environ, "BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0", "SEMIO_REPO_SELF_REINSTALL": "off"}
    try:
        answer = subprocess.run([os.path.expanduser("~/.local/bin/bun"), "-e", code, module, ROOT, str(megabytes)], cwd=ROOT, env=environment, capture_output=True, text=True, timeout=60)
        return json.loads(answer.stdout.strip().splitlines()[-1])
    except (OSError, ValueError, IndexError, subprocess.TimeoutExpired):
        return None


def asks_at_size():
    """Whether the live admission module puts the unit's size into the idle question; without it `room` answers for what a lease books."""
    return 'query.set("peak"' in read(os.path.join(FLEET, "🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts"))


def wait_for_room(megabytes):
    end = time.time() + 600
    while True:
        slots = room(megabytes)
        say(f"open workers with room for {megabytes} MB now: {'no answer' if slots is None else str(slots) + ' free slots'}")
        if slots:
            return True
        if a.even_without_room:
            say("compiling without room (--even-without-room): a BEFORE run, not a proof")
            return True
        if time.time() >= end:
            return False
        time.sleep(30)


def candidates():
    """Library crates of the fleet code whose last recorded compile here took 4 to 30 s and at most 1,024 MB, the smallest first."""
    found = []
    for folder, below, files in os.walk(FLEET):
        below[:] = [name for name in below if name not in ("node_modules", "target", ".cache")]
        if "Cargo.toml" not in files or "build.rs" in files:
            continue
        text = read(os.path.join(folder, "Cargo.toml"))
        package = re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', text, re.M | re.S)
        if not package or re.search(r"^proc-macro\s*=\s*true|^build\s*=", text, re.M):
            continue
        library = re.search(r'^\[lib\][^\[]*?^name\s*=\s*"([^"]+)"', text, re.M | re.S)
        crate = library.group(1) if library else package.group(1).replace("-", "_")
        try:
            home = float(read(os.path.join(CACHE, "c", crate)).strip())
        except ValueError:
            continue
        peaks = [value for _, value in peak_files(crate).values()]
        if 4000 <= home <= 30000 and peaks and 241 <= declared(max(peaks)) <= 1024:
            found.append((max(peaks), home, package.group(1), crate))
    return sorted(found)


def prove():
    say("room is asked of the scheduler " + ("at the unit's own size (the live code passes peak=)" if asks_at_size() else "for 2,048 MB (the live code passes no size)"))
    chosen = [row for row in candidates() if a.crate in (None, row[2], row[3])]
    if not chosen:
        say("no crate of the fleet code qualifies (4 to 30 s at home, measured, declaring 241 to 1,024 MB)")
        return 3
    if a.dry_run:
        for peak, home, package, crate in chosen[:10]:
            say(f"candidate {package}: {home / 1000:.1f} s at home, {peak} MB measured, declares at most {declared(peak)} MB")
        return 0
    environment = {key: value for key, value in os.environ.items() if key not in ("SEMIO_OFFLOAD", "SEMIO_OFFLOAD_RECEIVED", "SEMIO_BUILD_PASS_PLACEMENT", "SEMIO_OFFLOAD_FLEET_FIRST")}
    unmeasured = 0
    for peak, home, package, crate in chosen[: a.attempts]:
        if not wait_for_room(declared(peak)):
            say(f"no open worker had room for {declared(peak)} MB for 10 minutes: nothing can be said about the program")
            return 3
        before = peak_files(crate)
        since = int(time.time() * 1000)
        cfg = f"semio_fleet_proof_{since}"
        slot = glob.glob(os.path.join(ROOT, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/hub-slot.py"))[0]
        command = ["python3", "-I", slot, a.session, "repo", "--language=en", "cargo", "--store=shared", "--configuration=prototype", "--", "rustc", "-p", package, "--lib", "--", "--cfg", cfg]
        say(f"compiling {package} ({home / 1000:.1f} s at home, {peak} MB measured): {' '.join(command)}")
        child = subprocess.Popen(command, cwd=ROOT, env=environment)
        try:
            status = child.wait(timeout=7200)
        except BaseException:
            child.terminate()
            child.wait()
            raise
        sent = rows(os.path.join(CACHE, "x/offload.jsonl"), since, crate)
        done = [row for row in sent if row.get("kind") == "offload-run"]
        days = sorted({time.strftime("%Y-%m-%d", time.gmtime(at)) for at in (since / 1000, time.time())})
        waited = [row for day in days for row in rows(os.path.join(ROOT, f".cache/f/offload-counters/waits/{day}.jsonl"), since, crate)]
        for row in sent:
            say(f"  left in the caches: unit {row.get('key')}")
            say(f"  offload log: {row.get('kind')} origin={row.get('origin', '-')} reason={row.get('reason', '-')} total={row.get('milliseconds')} ms | {row.get('detail', '')[:200]}")
        for row in waited:
            say(f"  waits: way={row.get('way')} waited={row.get('waitedMs')} ms limit={row.get('limitMs')} ms home={row.get('homeMs', '-')} worker={row.get('workerMs', '-')} reason={row.get('reason', '-')}")
        used = [(path, value) for path, (at, value) in before.items() if peak_files(crate).get(path, (at, value))[0] != at]
        if status == 0 and done and not used:
            say("  the unit ran on a worker but had no measurement under its own profile (it declared a guess): not a proof, next crate")
            unmeasured += 1
            continue
        if status == 0 and done:
            path, measured = used[0]
            say(f"  the unit declared {declared(measured)} MB (measured {measured} MB, {os.path.basename(path)})")
            row = done[-1]
            waiting = next((item.get("waitedMs") for item in reversed(waited) if item.get("way") == "worker"), row.get("waitedMs", 0))
            say(f"PROVEN unit={crate} worker={row.get('origin')} waited={waiting} ms declared={declared(measured)} MB there={row.get('milliseconds')} ms home={int(home)} ms (last record before this run)")
            return 0
        say(f"  not on a worker (cargo exit {status}), {'next crate' if sent else 'the unit was never offered, next crate'}")
    say("NOT PROVEN: no measured proof unit reached a worker" + (f" ({unmeasured} ran there without a measurement)" if unmeasured else ""))
    return 1


def published():
    """Per other origin: the time of its publication and the units that ran on a worker, per day."""
    found = {}
    for path in glob.glob(os.path.join(a.store, "v1/origins/*/unit-waits.json")):
        origin = os.path.basename(os.path.dirname(path))
        if origin == a.own:
            continue
        try:
            report = json.loads(read(path))
            found[origin] = (report["atMs"], {day["day"]: day["worker"]["count"] for day in report["days"]})
        except (ValueError, KeyError, TypeError):
            pass
    return found


def watch():
    start = time.time() * 1000
    end = start + a.minutes * 60000
    first, last = {}, {}
    while True:
        for origin, (at, days) in published().items():
            if at >= start:
                first.setdefault(origin, (at, days))
                last[origin] = (at, days)
        sent = {origin: sum(max(0, count - first[origin][1].get(day, 0)) for day, count in last[origin][1].items()) for origin in last}
        now = time.time() * 1000
        say(f"watch {int((now - start) / 60000)} of {a.minutes:g} min: {len(first)} origins published, {sum(sent.values())} units ran on workers")
        if now >= end and (all(at >= end for at, _ in last.values()) or now >= end + 7 * 60000):
            break
        time.sleep(30)
    if not any(last[origin][0] > first[origin][0] for origin in last):
        say("CANNOT MEASURE: no other origin published twice in the window")
        return 3
    total = sum(sent.values())
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "units-before.json")
    try:
        before = json.loads(read(kept))
    except ValueError:
        before = None
    if a.skip_proof:
        with open(kept, "w", encoding="utf8") as handle:
            json.dump({"atMs": int(start), "minutes": a.minutes, "units": total, "origins": len(first)}, handle)
        say(f"BASELINE units={total} origins={len(first)} kept in {kept}")
        return 0
    say("baseline before the landing: " + ("none was taken" if before is None else f"{before['units']} units of {before['origins']} origins in {before['minutes']:g} min, started {int((start - before['atMs']) / 60000)} min before this count"))
    say("units sent by machine:", json.dumps({origin: count for origin, count in sorted(sent.items()) if count}))
    say(f"FLEET units={total} origins={len(first)}" + ("" if total else " ZERO: the landing goes back"))
    if total == 0 and before is not None and before["units"] == 0:
        say("zero before the landing as well: the count says nothing")
        return 3
    return 0 if total else 2


try:
    proof = 0 if a.skip_proof else prove()
    fleet = 0 if a.skip_watch or a.dry_run else watch()
except KeyboardInterrupt:
    say("cancelled")
    sys.exit(3)
code = 2 if fleet == 2 else proof or fleet
say(f"EXIT {code}")
sys.exit(code)
