"""🏗️ Which machines build the sync program themselves (`native/build.json` in their start folder)? Read from their attestations in the store alone; asks no machine.

usage: python3 -I who-builds-itself.py [hours]

When its turn for new code comes, a machine without the file attests "no native code of … is in the store and this machine does not build" (🏃️daemon/🔄️update/🦀️.rs). That sentence proves it. A machine that stays at "being prepared", or changes its program, may build. No sentence proves nothing.
"""
import json, os, sys, time

ORIGINS = "/Users/Shared/semio-store/v1/origins"
SILENT = 3600


def reasons(value):
    if isinstance(value, dict):
        if isinstance(value.get("reason"), str):
            yield value["reason"]
        for item in value.values():
            yield from reasons(item)
    elif isinstance(value, list):
        for item in value:
            yield from reasons(item)


end, proven, others, programs, alive = time.time() + float(sys.argv[1] if len(sys.argv) > 1 else 0) * 3600, {}, {}, {}, set()
while True:
    for origin in sorted(os.listdir(ORIGINS)):
        try:
            with open(f"{ORIGINS}/{origin}/attest.json", encoding="utf8") as file:
                attest = json.load(file)
        except (OSError, ValueError):
            continue
        if time.time() - attest["wallMs"] / 1000 > SILENT:
            continue
        alive.add(origin)
        now, program = time.strftime("%H:%M:%S"), str(attest.get("daemonDigest"))[:8]
        if programs.setdefault(origin, program) != program:
            print(f"{now} {origin} CHANGED ITS PROGRAM {programs[origin]} -> {program}", flush=True)
            programs[origin] = program
        for reason in reasons(attest):
            if "this machine does not build" in reason and origin not in proven:
                proven[origin] = now
                print(f"{now} {origin} does not build", flush=True)
            elif "native code is being prepared" in reason or "while they were" in reason:
                others.setdefault(origin, []).append(now)
    if time.time() >= end or alive and not alive - set(proven):
        break
    time.sleep(5)
print("proven not to build:", " ".join(sorted(proven)) or "none")
print("no proof:", " ".join(f"{origin}({programs[origin]}{', being prepared ' + str(len(others[origin])) + ' times' if origin in others else ''})" for origin in sorted(alive - set(proven))) or "none")
