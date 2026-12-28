"""☕️ The check after the rollout of `workers-stay-awake-stage`: one row per origin from the fleet store and the workers whose terminal `caffeinate` may be closed. Reads only.
A worker is on the list when its host record and its awake record are fresh, its state is `held` for at least the soak time, a holder is named and the record is of the version whose holder outlives the service (it names no `service`). The time goes on over a restart of the build agent while the same holder runs.
No record names the power source: a model known to have no battery is told apart, every other live Mac is listed as unknown.
SYNC is `paused` only when the activity record says `sync-paused`; `late` is a daemon that attests `sync: false` without that pause, which it also does while one turn of its loop takes longer than 30 s.
Usage: python3 -I after-rollout.py [<soak minutes, default 60>] [<origins folder>]"""
import json,os,re,sys,time
soak=float(sys.argv[1]) if len(sys.argv)>1 else 60
base=sys.argv[2] if len(sys.argv)>2 else "/Users/Shared/semio-store/v1/origins"
now=time.time()*1000
def read(origin,name):
    try:
        with open(os.path.join(base,origin,name),encoding="utf-8") as handle: return json.load(handle)
    except (OSError,ValueError): return None
def age(record,key): return None if record is None else (now-record[key])/60000
def show(value): return "-" if value is None else f"{value:.1f}"
closable,rest,other,locked,battery=[],[],[],[],[]
WITHOUT_BATTERY={"Mac13,1":"Mac Studio","Mac16,10":"Mac mini"}
print(f"{'ORIGIN':<11}{'SYSTEM':<8}{'HOST MIN':>9}{'SYNC':>8}{'AWAKE':>13}{'REC MIN':>9}{'FOR MIN':>9}{'HOLDER':>8}{'STARTS':>7}{'LOCKED':>8}  NOTE")
for origin in sorted((name for name in os.listdir(base) if re.fullmatch(r"g\d+-(server|m\d+)",name)),key=lambda name:(name.split("-")[0],int(re.sub(r"\D","",name.split("-")[1]) or 0))):
    host,attest,awake,activity=read(origin,"host.json"),read(origin,"attest.json"),read(origin,"awake.json"),read(origin,"activity.json")
    hosted,told,since=age(host,"atMs"),age(awake,"atMs"),age(awake,"sinceMs")
    heard=age(activity,"wallMs")
    sync="-" if heard is None or heard>10 else "paused" if activity["stage"]=="sync-paused" else "-" if attest is None else "on" if attest["sync"] else "late"
    live=hosted is not None and hosted<=5
    fresh=told is not None and told<=5
    if not live: note="not live: nothing is known about now"
    elif host["platform"]!="darwin": note="no macOS: caffeinate does not apply"
    elif awake is None: note="no record: "+{"paused":"sync is paused, the code does not arrive","late":"its replica is busy or behind, the code arrives late"}.get(sync,"the new build agent has not started yet")
    elif not fresh: note="record is old: does the build agent run?"
    elif awake["state"]!="held": note="not held: "+(", ".join(awake["lacking"]) or awake["state"])
    elif not awake["holder"]: note="no holder named"
    elif "service" in awake: note="held, but a restart of the service leaves a gap: keep the terminal until `awake-without-gap-stage` is live there"
    elif since<soak: note=f"held, wait until {soak:.0f} min"
    else: note="terminal may be closed"
    (closable if note=="terminal may be closed" else rest if live and host["platform"]=="darwin" else other).append(origin)
    if fresh and awake["screenLocked"] is True: locked.append(origin)
    if live and host["platform"]=="darwin" and host["model"]["id"] not in WITHOUT_BATTERY: battery.append(f"{origin} ({host['model']['id']})")
    print(f"{origin:<11}{(host or {}).get('platform','-'):<8}{show(hosted):>9}{sync:>8}{(awake or {}).get('state','-'):>13}{show(told):>9}{show(since):>9}{str((awake or {}).get('holder') or '-'):>8}{str((awake or {}).get('starts','-')):>7}{str((awake or {}).get('screenLocked','-')):>8}  {note}")
print("\nTerminal caffeinate may be closed on:",", ".join(closable) or "none yet")
print("Keep the terminal running on:",", ".join(rest) or "none")
print("Not judged (not live or no macOS):",", ".join(other) or "none")
print("Shows the lock screen:",", ".join(locked) or "none reported")
print("May have a battery, power source unknown:",", ".join(battery) or "none")
