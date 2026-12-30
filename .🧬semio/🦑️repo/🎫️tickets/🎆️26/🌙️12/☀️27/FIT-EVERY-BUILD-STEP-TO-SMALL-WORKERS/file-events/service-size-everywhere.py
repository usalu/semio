"""📉️ Every five minutes: how large macOS's file event service is on each machine, from the machines' own memory reports, with the number of our programs and the five largest others. Reads only. Usage: service-size-everywhere.py <until epoch seconds> <out.tsv>"""
import json, os, sys, time
B = "/Users/Shared/semio-store/v1/origins/"
def size(m):
    whole = [r["megabytes"] for r in m.get("daemons") or [] if r["name"] == "fseventsd"]; memory = [r["megabytes"] for r in m.get("others") or [] if "fseventsd" in r["command"]]
    return f"whole:{whole[0] if whole else '<4096'} in-memory:{memory[0] if memory else 'not among the largest'}"
while time.time() < float(sys.argv[1]):
    with open(sys.argv[2], "a") as out:
        for o in sorted(os.listdir(B)):
            try: m = json.load(open(B + o + "/memory.json"))
            except Exception: continue
            if time.time() - m["atMs"] / 1000 > 300: continue
            print(time.strftime("%d %H:%M"), o, size(m), m["host"]["compressedMegabytes"], m["host"]["swapUsedMegabytes"], m["subjects"]["count"], json.dumps([(r["megabytes"], r["command"][:40]) for r in m.get("others", [])[:5]], ensure_ascii=False), sep="\t", file=out)
    time.sleep(300)
