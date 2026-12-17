#!/usr/bin/env python3
"""🐕️ Independent oracle of the liveness watchdog decision. It shares no code with `../🟦️.ts`, `../🐚️.sh` or `../🔵️.ps1`: it replays every case of `🔣️.json` with the standard library alone, keeping the episode as a list of failed ticks instead of counters.
usage: 🐍️oracle.py cases           print {case name: [action, ...]} for every case of `🔣️.json` with the limits of `../🔣️.json` replaced by those of the case
       🐍️oracle.py plist <file>    print the parsed LaunchDaemon plist as JSON (standard library plistlib)
Python 3.9 compatible."""
import json,os,plistlib,sys
HERE=os.path.dirname(os.path.abspath(__file__))
POLICY=json.load(open(os.path.join(HERE,"..","🔣️.json"),encoding="utf8"))
LAW=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))

def replay(case):
    limits=dict(POLICY["limits"]); limits.update(case["limits"])
    reboots=list(case["reboots"]); episode=[]; stage="ok"; entered=0; answers=[]
    for step in case["steps"]:
        at=step["at"]; reboots=[t for t in reboots if at-t<limits["rebootWindowSeconds"]]
        if step["uptime"]<limits["bootGraceSeconds"] or not step["failed"]:
            episode=[]; stage="ok"; entered=0; answers.append("none"); continue
        episode.append(at); answer="none"
        if stage=="ok":
            if len(episode)>=limits["failureThreshold"] and at-episode[0]>=limits["windowSeconds"]: answer="evidence"; stage="evidence"; entered=at
        elif stage=="evidence":
            answer="detach"; stage="detach"; entered=at
        else:
            waited=at-entered>=limits["graceSeconds"] or stage=="held"
            if waited and len(reboots)<limits["maxReboots"]: answer="reboot"; stage="detach"; entered=at; reboots.append(at)
            elif waited and stage=="detach": answer="rate-limited"; stage="held"; entered=at
        answers.append(answer)
    return answers

if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1]=="cases": print(json.dumps({case["name"]:replay(case) for case in LAW["cases"]}))
    elif len(sys.argv)==3 and sys.argv[1]=="plist": print(json.dumps(plistlib.load(open(sys.argv[2],"rb"))))
    else: sys.exit(2)
