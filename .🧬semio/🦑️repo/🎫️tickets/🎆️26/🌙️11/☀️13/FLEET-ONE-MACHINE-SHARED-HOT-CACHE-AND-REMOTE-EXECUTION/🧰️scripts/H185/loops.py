import json,os,re,sys
ROOT="/Users/ueli/Documents/semio/"
BASE="🧰️framework/🔨️modules/🏃️process"
SCH="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H185/stage/tree/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/⏳️wait-bounds/🧬️schema/🔣️.json"
LOOP=re.compile(r"for ?\(;;\)|while ?\(true\)");TIMER=re.compile(r"setTimeout\(")
W={ # file fragment -> (status, bound, note en, note de); read = the loop was read
"🪦️death-note/":("bounded","deadline","waits for the crash report file until `waitMilliseconds`","wartet bis `waitMilliseconds` auf die Absturzdatei"),
"🪪️agent-sessions/🗄️store/":("bounded","deadline","session lock, 5 s, the expiry names the holder (pid, start, command, age)","Sitzungssperre, 5 s, der Ablauf nennt den Halter (Pid, Start, Befehl, Alter)"),
"🌡️host-capacity/📐️estimates/":("bounded","deadline","estimate store lock: ends at its deadline and the caller goes on without the store","Schätzungsspeicher-Sperre: endet an der Frist, der Aufrufer macht ohne Speicher weiter"),
"🌡️host-capacity/🔼️upgrade/":("bounded","control","waits for the holder to yield: ends by the cancel signal or the budget of the control","wartet, dass der Halter nachgibt: endet durch das Abbruchsignal oder das Budget der Steuerung"),
"🌡️host-capacity/🎫️gate/🟦️.ts":("bounded","control","rebuild request wait: ends by the control budget or the cancel signal","Neuaufbau-Anfrage: endet durch das Budget der Steuerung oder das Abbruchsignal"),
"🔒️leases/🟦️.ts":("bounded","deadline","lease waits end at `timeoutMs` or by signal; the timeout names resource and mode","Lease-Wartezeiten enden bei `timeoutMs` oder per Signal; der Ablauf nennt Ressource und Modus"),
"🦀️cargo-workspace/🔒️lock/🟦️.ts":("bounded","deadline","waits for another process refreshing Cargo.lock for `waitMaximumMilliseconds` (15 min), then a bilingual error with the resource and the next action","wartet höchstens `waitMaximumMilliseconds` (15 min) auf einen anderen Prozess, der Cargo.lock aktualisiert, dann ein zweisprachiger Fehler mit Ressource und nächstem Schritt"),
"🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts":("bounded","deadline","handover wait ends at `handoverWaitMilliseconds`; the main loop ends by signal, idle time or the tick limit","die Übergabe endet nach `handoverWaitMilliseconds`; die Hauptschleife endet durch Signal, Leerlaufzeit oder Tick-Grenze"),
}
UNREVIEWED=("♻️retirement/","🍎️image/🤲️shared-read/","📤️publication/🌐️platform/","💾️storage/🧱️fixed/","🧹️cleanup/🎛️command/","🍎️image/🪶️sparse/","🍎️image/👟️kick/","🍎️image/♻️reclaim/","🍎️image/🔁️detach/","🧩️component-pass/","🪓️termination/","🪟️windows/","🤝️yield/","📁️physical/","📂️descriptors/","🎰️jobserver/","📤️publication/🎛️owner/","🧭️routing/","🎟️admission/","🌡️host-capacity/🎫️gate/🤝️handover/")
rows={}
for dp,_,fs in os.walk(ROOT+BASE):
    if "🧪️" in dp or "tests" in dp or "node_modules" in dp: continue
    for f in fs:
        if not f.endswith((".ts",".mjs")) or ".test." in f: continue
        p=os.path.join(dp,f);t=open(p,encoding="utf8").read();rel=os.path.relpath(p,ROOT)
        uses=[u for u,r in (("loop",LOOP),("timer",TIMER)) if r.search(t)]
        if not uses: continue
        sleeper=bool(re.search(r"Promise.*setTimeout\(\s*\w+\s*,|pause\(|sleep\(",t)) and "timer" in uses
        w=next((v for k,v in W.items() if k in rel),None)
        if w: status,bound,en,de=w;review="read"
        elif any(k in rel for k in UNREVIEWED): status,bound,en,de="unreviewed","unknown","a pause or loop inside a retry or poll: its bound is not yet read","eine Pause oder Schleife in einem Wiederholen oder Abfragen: ihre Grenze ist noch nicht gelesen";review="pattern"
        elif "loop" in uses and not sleeper: status,bound,en,de="not-a-wait","none","a scan over data (directory, ancestors, stream): ends with the data","ein Durchlauf über Daten (Verzeichnis, Vorfahren, Strom): endet mit den Daten";review="pattern"
        else: status,bound,en,de="not-a-wait","none","a deadline, heartbeat, abort or housekeeping timer: it bounds waits and is not one","ein Frist-, Herzschlag-, Abbruch- oder Aufräum-Zeitgeber: er begrenzt Wartezeiten und ist keine";review="pattern"
        rows[rel[len(BASE)+1:]]={"file":rel,"uses":uses,"status":status,"bound":bound,"review":review,"note":{"en":en,"de":de}}
out=[rows[k] for k in sorted(rows)]
j=json.load(open(SCH));j["definitions"]["Loops"]={"const":{"patterns":{"loop":"for ?\\(;;\\)|while ?\\(true\\)","timer":"setTimeout\\("},"statuses":["bounded","not-a-wait","unreviewed"],"bounds":["deadline","attempts","control","signal","none","unknown"],"entries":out}}
json.dump(j,open(SCH,"w"),indent=2,ensure_ascii=False);open(SCH,"a").write("\n")
from collections import Counter
print(len(out),Counter(r["status"] for r in out))
