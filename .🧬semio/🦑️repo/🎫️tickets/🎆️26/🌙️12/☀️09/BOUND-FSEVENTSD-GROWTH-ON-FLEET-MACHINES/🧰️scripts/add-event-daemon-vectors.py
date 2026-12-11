#!/usr/bin/env python3
"""🧬️ Adds the event daemon generation (schema EventDaemonPolicy, EventDaemonCase, fixture eventDaemons) to the tiers schema and its shared vectors; idempotent."""
import json,os,sys
TIERS=sys.argv[1]
SCHEMA=os.path.join(TIERS,"🧬️schema","🔣️.json");FIXTURE=os.path.join(TIERS,"🧪️tests","🧫️fixtures","🔣️.json")
load=lambda p:json.load(open(p,encoding="utf8"))
def save(p,v):open(p,"w",encoding="utf8").write(json.dumps(v,indent=1,ensure_ascii=False)+"\n")
s=load(SCHEMA);d=s["definitions"]
d["EventDaemonPolicy"]={"description":"EN: the operating system daemon that delivers file events to every watcher of the machine (fseventsd on macOS), how its generation is read (process id and start time from the process listing) and how often. A daemon that was restarted (killall, crash, launchd) leaves every open stream silent, so a watcher that sees a new generation subscribes again at once and stops the helper monitors that hold a stream of the old one. DE: Der Betriebssystemdienst, der allen Beobachtern der Maschine Dateiereignisse liefert (fseventsd unter macOS), wie seine Generation gelesen wird (Prozessnummer und Startzeit aus der Prozessliste) und wie oft. Ein neu gestarteter Dienst (killall, Absturz, launchd) lässt jeden offenen Strom verstummen, daher abonniert ein Beobachter, der eine neue Generation sieht, sofort neu und beendet die Hilfsmonitore, die einen Strom der alten halten.","const":{"platforms":["darwin"],"program":"fseventsd","listing":["ps","-axo","pid=,lstart=,comm="],"checkEveryMs":15000,"timeoutMs":10000}}
d["EventDaemonCase"]={"description":"EN: a sequence of process listings read one after another from no known daemon; each step names the process id known afterwards (null: none yet) and whether the step saw a restart. DE: Eine Folge von Prozesslisten, nacheinander gelesen, ohne bekannten Dienst zu Beginn; jeder Schritt nennt die danach bekannte Prozessnummer (null: noch keine) und ob der Schritt einen Neustart sah.","type":"object","additionalProperties":False,"required":["name","steps"],"properties":{"name":{"type":"string","minLength":1},"steps":{"type":"array","minItems":1,"items":{"type":"object","additionalProperties":False,"required":["listing","pid","restarted"],"properties":{"listing":{"type":"string"},"pid":{"type":["integer","null"],"minimum":1},"restarted":{"type":"boolean"}}}}}}
f=d["Fixture"]
if "eventDaemons" not in f["required"]:f["required"]=sorted(f["required"]+["eventDaemons"])
f["properties"]["eventDaemons"]={"type":"array","items":{"$ref":"#/definitions/EventDaemonCase"}}
save(SCHEMA,s)
L=lambda *rows:"\n".join(rows)+"\n"
old="92133 Mon Dec  7 08:12:44 2026     /System/Library/Frameworks/CoreServices.framework/Versions/A/Frameworks/FSEvents.framework/Versions/A/Support/fseventsd"
new="71404 Wed Dec  9 22:36:01 2026     /System/Library/Frameworks/CoreServices.framework/Versions/A/Frameworks/FSEvents.framework/Versions/A/Support/fseventsd"
reused="92133 Wed Dec  9 23:00:00 2026     /System/Library/Frameworks/CoreServices.framework/Versions/A/Frameworks/FSEvents.framework/Versions/A/Support/fseventsd"
other="  585 Mon Nov 23 06:00:01 2026     /System/Library/CoreServices/Finder.app/Contents/MacOS/Finder"
x=load(FIXTURE)
x["eventDaemons"]=[
 {"name":"the first daemon seen is the baseline and the same daemon again is no restart","steps":[{"listing":L(other,old),"pid":92133,"restarted":False},{"listing":L(old,other),"pid":92133,"restarted":False}]},
 {"name":"a new process id is a restart","steps":[{"listing":L(old),"pid":92133,"restarted":False},{"listing":L(other,new),"pid":71404,"restarted":True},{"listing":L(new),"pid":71404,"restarted":False}]},
 {"name":"a reused process id with a new start time is a restart","steps":[{"listing":L(old),"pid":92133,"restarted":False},{"listing":L(reused),"pid":92133,"restarted":True}]},
 {"name":"an empty listing or one without the daemon keeps the known daemon and is no restart","steps":[{"listing":L(old),"pid":92133,"restarted":False},{"listing":"","pid":92133,"restarted":False},{"listing":L(other),"pid":92133,"restarted":False},{"listing":L(new),"pid":71404,"restarted":True}]},
 {"name":"nothing seen yet stays unknown","steps":[{"listing":L(other),"pid":None,"restarted":False},{"listing":L(new),"pid":71404,"restarted":False}]},
 {"name":"only the exact program name counts","steps":[{"listing":L("  700 Wed Dec  9 10:00:00 2026     /usr/local/bin/myfseventsd","  701 Wed Dec  9 10:00:00 2026     /opt/fseventsd-helper",old),"pid":92133,"restarted":False}]},
 {"name":"the spacing of the start time does not make a restart","steps":[{"listing":L(new),"pid":71404,"restarted":False},{"listing":L("71404   Wed  Dec 9  22:36:01  2026 /System/Library/Frameworks/CoreServices.framework/Versions/A/Frameworks/FSEvents.framework/Versions/A/Support/fseventsd"),"pid":71404,"restarted":False}]},
 {"name":"of two daemons the lowest process id counts and lines that are no process are skipped","steps":[{"listing":L("garbage line","90000 Wed Dec  9 10:00:00 2026     /x/fseventsd",new),"pid":71404,"restarted":False}]}
]
save(FIXTURE,x)
print("ok",len(x["eventDaemons"]))
