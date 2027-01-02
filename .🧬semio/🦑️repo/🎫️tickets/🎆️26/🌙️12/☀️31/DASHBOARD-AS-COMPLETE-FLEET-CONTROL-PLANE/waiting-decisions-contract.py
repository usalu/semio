import json,os,glob,pathlib
S=pathlib.Path(os.path.expanduser('~/.local/share/semio'))
dash=glob.glob('🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard')[0]
rel=dash+'/✋️waiting-decisions'
stage=S/'waiting-decisions-CONTRACT-stage'; base=stage/'tree'/rel
def put(p,t):
    f=base/p; f.parent.mkdir(parents=True,exist_ok=True); f.write_text(t)
j=lambda v: json.dumps(v,ensure_ascii=False,indent=1)+'\n'
count={"type":"integer","minimum":0,"maximum":9007199254740991}
text=lambda en,de:{"en":en,"de":de}
origin="^[a-z0-9][a-z0-9-]{0,39}$"
schema={"$schema":"http://json-schema.org/draft-07/schema#","title":"Waiting decisions / Wartende Entscheidungen",
"description":"What the file sync of this machine holds back until its person decides. Read on this machine, shown on this machine, never written to a shared record. / Was der Dateiabgleich dieser Maschine zurückhält, bis ihre Person entscheidet. Hier gelesen, hier gezeigt, nie in einen geteilten Eintrag geschrieben. The records of the sync are read leniently: a field or list this version does not know is ignored, never a reason to refuse. / Die Datensätze des Abgleichs werden nachsichtig gelesen: Ein unbekanntes Feld oder eine unbekannte Liste wird übergangen und ist nie ein Grund zur Ablehnung.",
"$ref":"#/definitions/Reading","definitions":{
"Policy":{"description":"Up to `freshMs` a record is current; up to `unknownMs` its number is shown with its age; older, or more than `freshMs` in the future, is unknown. The sync writes at most `fullAt` entries. / Bis `freshMs` gilt ein Datensatz als aktuell; bis `unknownMs` erscheint seine Zahl mit ihrem Alter; älter oder mehr als `freshMs` in der Zukunft ist unbekannt.","const":{"freshMs":60000,"unknownMs":1800000,"fullAt":8,"joinedDays":14,"maximumBytes":1048576}},
"Kinds":{"description":"Every kind the sync writes. `decision` waits for the person; `files` says where its number of files stands: `count`, the text `reason`, or `one` a row of the list of waiting files. `ways` are what the person can do; no way names a command, because confirming sends deletions to every machine. `notice` needs no person here. A kind in neither list is shown by name, never dropped. / Jede Art, die der Abgleich schreibt. `files` sagt, wo die Zahl der Dateien steht. Kein Weg nennt einen Befehl, weil ein Bestätigen Löschungen an alle Maschinen sendet.",
"const":{"decision":{
 "publish-paused":{"files":"count","text":text("You deleted these files. The deletion is held here; the other machines still have them.","Sie haben diese Dateien gelöscht. Die Löschung wird hier angehalten; die anderen Maschinen haben sie noch."),"ways":[text("To keep them, put the files back.","Um sie zu behalten, die Dateien zurücklegen."),text("To delete them on all machines, ask the repo team before anything is confirmed.","Um sie auf allen Maschinen zu löschen, das repo-Team fragen, bevor etwas bestätigt wird.")]},
 "apply-quarantined":{"files":"count","text":text("{origin} deleted these files. They are still here.","{origin} hat diese Dateien gelöscht. Hier sind sie noch vorhanden."),"ways":[text("Ask the repo team whether they stay or go, before anything is confirmed or discarded.","Das repo-Team fragen, ob sie bleiben oder gehen, bevor etwas bestätigt oder verworfen wird.")]},
 "root-vacant":{"files":"count","text":text("The folder of these files is missing or empty. Nothing is deleted elsewhere.","Der Ordner dieser Dateien fehlt oder ist leer. Anderswo wird nichts gelöscht."),"ways":[text("Bring the folder back, for example connect its drive. This line then ends by itself.","Den Ordner zurückbringen, zum Beispiel das Laufwerk verbinden. Diese Zeile endet dann von selbst.")]},
 "rebaseline-at-risk":{"files":"reason","text":text("Urgent: these files hold work that was never sent, and this machine sends nothing until it is settled.","Dringend: Diese Dateien enthalten Arbeit, die nie gesendet wurde, und diese Maschine sendet nichts, bis das geklärt ist."),"ways":[text("Ask the repo team. Change nothing by hand.","Das repo-Team fragen. Nichts von Hand ändern.")]},
 "held":{"files":"one","text":text("You changed these files, and {origin} sent another version first. Yours is not sent.","Sie haben diese Dateien geändert, und {origin} hat zuvor eine andere Fassung gesendet. Ihre ist nicht gesendet."),"ways":[text("Your text stays in the file. Ask the repo team.","Ihr Text bleibt in der Datei. Das repo-Team fragen.")]}},
 "notice":["clash-kept","held-unsent","old-unsent","set-left-out","set-stuck","stale-base-write","stale-put-held","unpublished-kept"]}},
"Texts":{"description":"Every sentence of the line, without a default language. / Alle Sätze der Zeile, ohne Standardsprache.","const":{
 "one":text("1 file of yours waits for your decision","1 Datei von Ihnen wartet auf Ihre Entscheidung"),
 "many":text("{files} files of yours wait for your decision","{files} Dateien von Ihnen warten auf Ihre Entscheidung"),
 "atLeast":text("At least {files} files of yours wait for your decision","Mindestens {files} Dateien von Ihnen warten auf Ihre Entscheidung"),
 "agedOne":text("{line}, as of 1 minute ago","{line}, Stand vor 1 Minute"),
 "agedMany":text("{line}, as of {minutes} minutes ago","{line}, Stand vor {minutes} Minuten"),
 "other":text("the other version: {kept}","die andere Fassung: {kept}"),
 "keysOne":text("1 private key is not sent; it is never named here","1 privater Schlüssel ist nicht gesendet; er wird hier nie genannt"),
 "keysMany":text("{files} private keys are not sent; they are never named here","{files} private Schlüssel sind nicht gesendet; sie werden hier nie genannt"),
 "keysMore":text("They stay on this machine on purpose. A made-up key in a test file counts too.","Sie bleiben mit Absicht auf dieser Maschine. Auch ein erfundener Schlüssel in einer Testdatei zählt."),
 "unknown":text("Unknown whether files of yours wait for your decision: {reason}","Unbekannt, ob Dateien von Ihnen auf Ihre Entscheidung warten: {reason}"),
 "missing":text("the file sync has written no record","der Dateiabgleich hat keinen Eintrag geschrieben"),
 "damaged":text("the record of the file sync cannot be read","der Eintrag des Dateiabgleichs ist nicht lesbar"),
 "old":text("the file sync has stopped reporting","der Dateiabgleich meldet nichts mehr"),
 "full":text("the record of the file sync is full of other notices","der Eintrag des Dateiabgleichs ist voll mit anderen Meldungen"),
 "more":text("and {more} more; the sync does not keep their names","und {more} weitere; der Abgleich bewahrt ihre Namen nicht auf"),
 "starting":text("the file sync has just started and is still looking","der Dateiabgleich ist gerade gestartet und sieht noch nach"),
 "unsentOne":text("1 file of yours is not sent yet","1 Datei von Ihnen ist noch nicht gesendet"),
 "unsentMany":text("{files} files of yours are not sent yet","{files} Dateien von Ihnen sind noch nicht gesendet"),
 "joinedOne":text("1 file of yours was joined with another version; nothing to decide","1 Datei von Ihnen wurde mit einer anderen Fassung zusammengeführt; nichts zu entscheiden"),
 "joinedMany":text("{files} files of yours were joined with other versions; nothing to decide","{files} Dateien von Ihnen wurden mit anderen Fassungen zusammengeführt; nichts zu entscheiden"),
 "joinedFrom":text("from {origin}; your former text: {former}","von {origin}; Ihr früherer Text: {former}"),
 "joinedGone":text("from {origin}; your former text is no longer kept","von {origin}; Ihr früherer Text ist nicht mehr vorhanden"),
 "unrecognized":text("The file sync reports something this dashboard does not know: {kinds}. See `repo replica status`.","Der Dateiabgleich meldet etwas, das dieses Dashboard nicht kennt: {kinds}. Siehe `repo replica status`.")}},
"Reading":{"oneOf":[{"$ref":"#/definitions/Known"},{"$ref":"#/definitions/Unknown"}]},
"Unknown":{"type":"object","additionalProperties":False,"required":["state","reason"],"properties":{"state":{"const":"unknown"},"reason":{"enum":["missing","damaged","old","full","starting"]}}},
"Known":{"type":"object","additionalProperties":False,"required":["state","minutes","files","atLeast","unnamed","decisions","unrecognized","unsent","keys","joined"],"properties":{"state":{"const":"known"},"minutes":{**count,"description":"0 while current, else the age of the oldest record in whole minutes / 0, solange aktuell, sonst das Alter in ganzen Minuten"},"unnamed":{**count,"description":"Held files the list leaves out / Zurückgehaltene Dateien, die in der Liste fehlen"},"keys":count,"files":count,"atLeast":{"type":"boolean"},"decisions":{"type":"array","items":{"$ref":"#/definitions/Decision"}},"unrecognized":{"type":"array","items":{"type":"string"}},"unsent":{"type":"object","additionalProperties":False,"required":["files","paths"],"properties":{"files":count,"paths":{"type":"array","items":{"type":"string"}}}},"joined":{"type":"array","items":{"$ref":"#/definitions/Joined"}}}},
"Joined":{"description":"One file whose two versions the sync joined: information, never counted as waiting. `origin` names a machine, never a person. / Eine Datei, deren zwei Fassungen der Abgleich zusammengeführt hat: Auskunft, zählt nie als wartend. `origin` nennt eine Maschine, nie eine Person.","type":"object","additionalProperties":False,"required":["path","atMs","origin","former"],"properties":{"path":{"type":"string"},"atMs":count,"origin":{"type":"string","pattern":origin},"former":{"type":["string","null"]}}},
"Decision":{"description":"One group of files that waits, oldest first. `more` counts the files whose names the source does not give. / Eine Gruppe wartender Dateien, älteste zuerst. `more` zählt Dateien, deren Namen die Quelle nicht nennt.","type":"object","additionalProperties":False,"required":["kind","origin","sinceMs","files","rows","more"],"properties":{"kind":{"type":"string"},"origin":{"type":"string","pattern":origin},"sinceMs":count,"files":count,"rows":{"type":"array","items":{"type":"object","additionalProperties":False,"required":["path","kept"],"properties":{"path":{"type":"string"},"kept":{"type":["string","null"],"description":"Where the other version lies / Wo die andere Fassung liegt"}}}},"more":count}}}}
put('🧬️schema/🔣️.json',j(schema))
now=1798824600000
def f(kind,org,n,since,paths,**k): return {"version":1,"kind":kind,"origin":org,"reason":k.pop("reason","share"),"count":n,"sinceMs":since,"sample":paths,"en":"x","de":"x",**k}
def rec(*fs,wall=now-5000,**k): return {"version":1,"wallMs":wall,**({"findings":list(fs)} if fs else {}),**k}
def dec(kind,org,since,n,paths,kept=None): return {"kind":kind,"origin":org,"sinceMs":since,"files":n,"rows":[{"path":p,"kept":kept} for p in paths],"more":n-len(paths)}
def hel(org,since,n,paths): return {**dec("held",org,since,n,[]),"rows":[{"path":p,"kept":".cache/f/lost/"+p} for p in paths],"more":n-len(paths)}
def known(files,ds=(),atl=False,unr=(),uns=(),joi=(),minutes=0,unnamed=0,keys=0,unsn=None): return {"state":"known","minutes":minutes,"files":files,"atLeast":atl,"unnamed":unnamed,"decisions":list(ds),"unrecognized":list(unr),"unsent":{"files":len(uns) if unsn is None else unsn,"paths":list(uns)},"keys":keys,"joined":list(joi)}
unk=lambda r:{"state":"unknown","reason":r}
U=text
line=lambda n:U(f"{n} files of yours wait for your decision",f"{n} Dateien von Ihnen warten auf Ihre Entscheidung")
sch=schema["definitions"]["Texts"]["const"]
unkline=lambda r:{l:sch["unknown"][l].replace("{reason}",sch[r][l]) for l in("en","de")}
unrl=lambda k:{l:sch["unrecognized"][l].replace("{kinds}",k) for l in("en","de")}
old=1798800193845
hub=["put-back.sh","d/000.diff","d/001.diff","d/002.diff","d/003.diff"]
stale=f("stale-put-held","g1-m01",1,1798807161887,[],path="a/b.ts",event="e",lastMs=1798807161887)
C=[]
three7=[f("publish-paused","g1-m07",3,old,["a","b","c"])]
H=lambda p,o,since:{"path":p,"sinceMs":since,"theirs":{"origin":o,"sha256":"0"*64},"kept":".cache/f/lost/"+p}
W=lambda held=(),unsent=(),at=now-5000,complete=True,total=None:{"version":1,"total":total or {"held":len(held),"unsent":len(unsent),"keys":0},"atMs":at,"complete":complete,"held":list(held),"unsent":[{"path":p,"sinceMs":old} for p in unsent]}
def case(name,why,record,reading,lines,**k): C.append({"name":name,"why":why,"nowMs":now,"health":record,**{"waiting":W(),"joined":None,**k},"reading":reading,"lines":lines})
case("nothing-waits","No entries: no line.",rec(),known(0),[])
case("three-files","The sentence of the order.",rec(f("publish-paused","g1-m07",3,old,["a.ts","b.ts","c.ts"])),known(3,[dec("publish-paused","g1-m07",old,3,["a.ts","b.ts","c.ts"])]),[line(3)])
case("one-file","Singular in both languages.",rec(f("apply-quarantined","g1-m01",1,old,["a.ts"])),known(1,[dec("apply-quarantined","g1-m01",old,1,["a.ts"])]),[sch["one"]])
case("hub-on-1-january","Shape of the hub's real record: 306 files but five names, and notices that need no person.",rec(f("publish-paused","g1-server",306,old,hub),*[stale]*4),known(306,[dec("publish-paused","g1-server",old,306,hub)]),[line(306)])
case("only-notices","Nothing the person can settle: no line.",rec(stale),known(0),[])
case("two-groups-oldest-first","Own and another machine's deletions add up; the older group comes first.",rec(f("publish-paused","g1-m07",2,old+1000,["x","y"]),f("apply-quarantined","g1-m01",4,old,["p"])),known(6,[dec("apply-quarantined","g1-m01",old,4,["p"]),dec("publish-paused","g1-m07",old+1000,2,["x","y"])]),[line(6)])
case("full-record","All eight places taken: there may be more.",rec(f("publish-paused","g1-m07",2,old,["x","y"]),*[stale]*7),known(2,[dec("publish-paused","g1-m07",old,2,["x","y"])],True),[{l:sch["atLeast"][l].replace("{files}","2") for l in("en","de")}])
case("full-of-notices","A full record without a decision may hide one: unknown.",rec(*[stale]*8),unk("full"),[unkline("full")])
case("own-work-kept","Listed in the first record and in the list of waiting files: counted once.",rec(f("unpublished-kept","g1-m01",35,old,[],path="a")),known(1,[hel("g1-m01",old,1,["a"])]),[sch["one"]],waiting=W([H("a","g1-m01",old)]))
case("list-missing","No list of waiting files: unknown, never 0.",rec(),unk("missing"),[unkline("missing")],waiting=None)
case("number-in-the-reason","This kind states its number of files as text.",rec(f("rebaseline-at-risk","g1-m07",50,old,[],reason="12")),known(12,[dec("rebaseline-at-risk","g1-m07",old,12,[])]),[line(12)])
case("reason-without-a-number","No number where one belongs: unknown, not a guess.",rec(f("rebaseline-at-risk","g1-m07",50,old,[],reason="many")),unk("damaged"),[unkline("damaged")])
case("folder-missing","A vacant folder.",rec(f("root-vacant","g1-m07",40,old,["d/a"])),known(40,[dec("root-vacant","g1-m07",old,40,["d/a"])]),[line(40)])
case("seven-entries","One place is free: the number is exact.",rec(*three7,*[stale]*6),known(3,[dec("publish-paused","g1-m07",old,3,["a","b","c"])]),[line(3)])
case("eight-deletions","Eight machines' deletions fill the record without any other kind: a ninth would be left out.",rec(*[f("apply-quarantined",f"g1-m0{n}",1,old,["a"]) for n in range(1,9)]),known(8,[dec("apply-quarantined",f"g1-m0{n}",old,1,["a"]) for n in range(1,9)],True),[{l:sch["atLeast"][l].replace("{files}","8") for l in("en","de")}])
case("unrecognized-kind","A kind of a newer sync is named, not dropped and not counted.",rec(f("brand-new","g1-m07",9,old,["x"])),known(0,[],False,["brand-new"]),[unrl("brand-new")])
case("missing","No record: unknown, never 0.",None,unk("missing"),[unkline("missing")])
case("broken-text","Not JSON: unknown.",{"$raw":"{\"version\":1,"},unk("damaged"),[unkline("damaged")])
case("other-version","Another form of the record: unknown.",{"version":2,"wallMs":now},unk("damaged"),[unkline("damaged")])
case("no-time","A record without its time cannot be trusted.",{"version":1},unk("damaged"),[unkline("damaged")])
case("name-that-would-change-the-command","A machine name ends up in a command to copy: anything but a plain name makes the record unreadable.",rec(f("apply-quarantined","g1-m01; rm -rf x",1,old,["a"])),unk("damaged"),[unkline("damaged")])
case("just-fresh","Exactly at the limit is current.",rec(wall=now-60000),known(0),[])
three=[f("publish-paused","g1-m07",3,old,["a","b","c"])]; D3=dec("publish-paused","g1-m07",old,3,["a","b","c"])
aged=lambda l,n:{k:sch["agedOne" if n==1 else "agedMany"][k].replace("{line}",l[k]).replace("{minutes}",str(n)) for k in("en","de")}
case("one-minute","One millisecond past current: the number with its age.",rec(*three,wall=now-60001),known(3,[D3],minutes=1),[aged(line(3),1)])
case("four-minutes","A slow machine in a long round: the last number, no flicker.",rec(*three,wall=now-4*60000-9000),known(3,[D3],minutes=4),[aged(line(3),4)])
case("nothing-four-minutes-ago","Nothing waited then: no line.",rec(wall=now-240000),known(0,minutes=4),[])
case("thirty-minutes","The last age shown.",rec(*three,wall=now-1800000),known(3,[D3],minutes=30),[aged(line(3),30)])
case("too-old","One millisecond later: unknown.",rec(*three,wall=now-1800001),unk("old"),[unkline("old")])
case("from-the-future","A clock far ahead is as unreliable as an old record.",rec(wall=now+60001),unk("old"),[unkline("old")])
case("too-large","Larger than allowed: not read.",{"$bytes":1048577},unk("damaged"),[unkline("damaged")])
Jn=lambda p,o,at,former:{"path":p,"atMs":at,"mine":{"sha256":"0"*64,"writtenMs":at},"theirs":{"origin":o,"sha256":"1"*64,"hlc":"h"},"result":{"sha256":"2"*64},"former":former}
day=86400000
j1=Jn("a/b.rs","g1-m07",now-day,".cache/f/lost/x/b.rs"); J1={"path":"a/b.rs","atMs":now-day,"origin":"g1-m07","former":".cache/f/lost/x/b.rs"}
T=lambda k,n=None:{l:sch[k][l].replace("{files}",str(n)) for l in("en","de")}
case("held-files","Three files another machine overtook, grouped by that machine, each with its name.",rec(),known(3,[hel("g1-m01",old,2,["a","c"]),hel("g1-m07",old+1,1,["b"])]),[line(3)],waiting=W([H("a","g1-m01",old),H("b","g1-m07",old+1),H("c","g1-m01",old+2)]))
case("held-and-deleted","Both sources add up.",rec(f("publish-paused","g1-m07",2,old,["x","y"])),known(3,[dec("publish-paused","g1-m07",old,2,["x","y"]),hel("g1-m01",old+5,1,["a"])]),[line(3)],waiting=W([H("a","g1-m01",old+5)]))
case("still-looking","Just started and nothing found yet: not known, never 0.",rec(),unk("starting"),[unkline("starting")],waiting=W(complete=False))
case("still-looking-but-found","Just started, one found: at least one.",rec(),known(1,[hel("g1-m01",old,1,["a"])],True),[T("atLeast",1)],waiting=W([H("a","g1-m01",old)],complete=False))
case("waiting-too-old","The second record stopped: unknown, even while the first is fresh.",rec(),unk("old"),[unkline("old")],waiting=W(at=now-1800001))
case("waiting-damaged","The second record is unreadable: unknown.",rec(),unk("damaged"),[unkline("damaged")],waiting={"$raw":"{"})
case("unsent-is-its-own-line","Not sent yet is no decision.",rec(),known(0,uns=["p","q"]),[T("unsentMany",2)],waiting=W(unsent=["p","q"]))
case("joined-is-its-own-line","Joined texts are information.",rec(),known(0,joi=[J1]),[T("joinedOne")],joined={"version":1,"joined":[j1]})
case("all-three-lines","The decision first, then what is not sent, then what was joined.",rec(),known(1,[hel("g1-m01",old,1,["a"])],uns=["p"],joi=[J1]),[sch["one"],T("unsentOne"),T("joinedOne")],waiting=W([H("a","g1-m01",old)],["p"]),joined={"version":1,"joined":[j1]})
case("joined-too-long-ago","Older than 14 days: gone.",rec(),known(0),[],joined={"version":1,"joined":[Jn("a","g1-m07",now-14*day-1,None)]})
case("former-text-gone","The former text may be gone; the line stays.",rec(),known(0,joi=[{"path":"a","atMs":now-day,"origin":"g1-m07","former":None}]),[T("joinedOne")],joined={"version":1,"joined":[Jn("a","g1-m07",now-day,None)]})
case("joined-damaged","An unreadable list of information never hides a decision.",rec(f("publish-paused","g1-m07",3,old,["a","b","c"])),known(3,[dec("publish-paused","g1-m07",old,3,["a","b","c"])]),[line(3)],joined={"$raw":"x"})
case("more-held-than-listed","The totals count, also what the list leaves out.",rec(),known(12,[hel("g1-m01",old,1,["a"])],unnamed=11,uns=["p"],unsn=91),[line(12),T("unsentMany",91)],waiting=W([H("a","g1-m01",old)],["p"],total={"held":12,"unsent":91,"keys":0}))
case("private-key","A private key is counted, never named.",rec(),known(0,keys=1),[sch["keysOne"]],waiting=W(total={"held":0,"unsent":0,"keys":1}))
case("total-below-the-list","The record contradicts itself: unknown.",rec(),unk("damaged"),[unkline("damaged")],waiting=W([H("a","g1-m01",old)],total={"held":0,"unsent":0,"keys":0}))
more=lambda d:{**d,"laterField":{"any":[1,"x",None]}}
case("fields-of-a-later-sync","Fields this version does not know, at every level of all three records, change nothing.",more(rec(more(f("publish-paused","g1-m07",2,old,["x","y"])))),known(3,[dec("publish-paused","g1-m07",old,2,["x","y"]),hel("g1-m01",old+5,1,["a"])],uns=["p"],joi=[J1]),[line(3),T("unsentOne"),T("joinedOne")],waiting=more({**W([more(H("a","g1-m01",old+5))]),"unsent":[more({"path":"p","sinceMs":old})],"total":more({"held":1,"unsent":1,"keys":0})}),joined=more({"version":1,"joined":[more(j1)]}))
case("a-third-list","A list a later sync adds beside the two is ignored, not counted and no reason to refuse.",rec(),known(0),[],waiting={**W(),"joining":[{"path":"q","sinceMs":old,"theirs":{"origin":"g1-m07","sha256":"0"*64}}]})
case("kinds-of-the-next-sync","The same facts as sentences in the first record are not counted twice.",rec(f("held-unsent","g1-m07",35,old,[],path="a"),f("clash-kept","g1-m07",1,old,[],path="a")),known(1,[hel("g1-m01",old,1,["a"])]),[sch["one"]],waiting=W([H("a","g1-m01",old)]))
put('🧪️tests/🧫️fixtures/🔣️.json',j({"version":1,"cases":C}))
put('🧪️tests/🔮️oracle/🐍️.py','''"""✋️ An independent second implementation from the standard library alone: what waits for the person, and the lines shown."""

import json
import pathlib
import re
import sys

MODULE = pathlib.Path(__file__).resolve().parents[2]
RULES = json.loads((MODULE / "🧬️schema/🔣️.json").read_text("utf-8"))["definitions"]
POLICY, KINDS, TEXTS = (RULES[name]["const"] for name in ("Policy", "Kinds", "Texts"))
ORIGIN = re.compile(r"[a-z0-9][a-z0-9-]{0,39}")


def unknown(reason):
    return {"state": "unknown", "reason": reason}


def record(body, clock):
    """📄️ A parsed record or the reason why there is none."""
    if body is None:
        return None, "missing"
    if body.get("$bytes", 0) > POLICY["maximumBytes"]:
        return None, "damaged"
    try:
        body = json.loads(body["$raw"]) if "$raw" in body else body
    except ValueError:
        return None, "damaged"
    sound = body.get("version") == 1 and (clock is None or type(body.get(clock)) is int)
    return (body, None) if sound else (None, "damaged")


def number(entry):
    """🔢️ How many files one entry of the first record stands for; none where the record states no number."""
    where = KINDS["decision"][entry["kind"]]["files"]
    if where == "reason":
        return int(entry["reason"]) if re.fullmatch(r"[0-9]{1,15}", entry["reason"]) else None
    return max(entry["count"], len(entry["sample"]))


def reading(health, waiting, joined, now):
    first, fault = record(health, "wallMs")
    if fault:
        return unknown(fault)
    second, fault = record(waiting, "atMs")
    if fault:
        return unknown(fault)
    entries, held = first.get("findings", []), second["held"]
    if not all(ORIGIN.fullmatch(name) for name in [entry["origin"] for entry in entries] + [row["theirs"]["origin"] for row in held]):
        return unknown("damaged")
    times = [first["wallMs"], second["atMs"]]
    oldest = max(now - time for time in times)
    if oldest > POLICY["unknownMs"] or min(now - time for time in times) < -POLICY["freshMs"]:
        return unknown("old")
    parts = []
    for entry in entries:
        if entry["kind"] in KINDS["decision"]:
            files = number(entry)
            if files is None:
                return unknown("damaged")
            parts.append((entry["kind"], entry["origin"], entry["sinceMs"], files, [{"path": path, "kept": None} for path in entry["sample"]]))
    parts += [("held", row["theirs"]["origin"], row["sinceMs"], 1, [{"path": row["path"], "kept": row["kept"]}]) for row in held]
    groups = {}
    for kind, origin, since, files, rows in parts:
        found = groups.setdefault((kind, origin), {"kind": kind, "origin": origin, "sinceMs": since, "files": 0, "rows": []})
        found["sinceMs"] = min(found["sinceMs"], since)
        found["files"] += files
        found["rows"] += rows
    groups = sorted(groups.values(), key=lambda row: (row["sinceMs"], row["kind"], row["origin"]))
    for row in groups:
        row["more"] = row["files"] - len(row["rows"])
    total = second["total"]
    unsent = [row["path"] for row in second["unsent"]]
    if total["held"] < len(held) or total["unsent"] < len(unsent):
        return unknown("damaged")
    unnamed = total["held"] - len(held)
    files = sum(row["files"] for row in groups) + unnamed
    full, looking = len(entries) >= POLICY["fullAt"], not second["complete"]
    if not files and (full or looking):
        return unknown("starting" if looking else "full")
    strangers = sorted({entry["kind"] for entry in entries} - set(KINDS["decision"]) - set(KINDS["notice"]))
    third, _ = record(joined, None)
    news = [{"path": row["path"], "atMs": row["atMs"], "origin": row["theirs"]["origin"], "former": row["former"]} for row in (third or {}).get("joined", []) if now - row["atMs"] <= POLICY["joinedDays"] * 86_400_000]
    minutes = oldest // 60_000 if oldest > POLICY["freshMs"] else 0
    return {"state": "known", "minutes": minutes, "files": files, "atLeast": full or looking, "unnamed": unnamed, "decisions": groups, "unrecognized": strangers, "unsent": {"files": total["unsent"], "paths": unsent}, "keys": total["keys"], "joined": news}


def lines(found, language):
    say = lambda key, **values: TEXTS[key][language].format(**values)
    if found["state"] == "unknown":
        return [say("unknown", reason=say(found["reason"]))]
    shown = []
    if found["atLeast"]:
        shown.append(say("atLeast", files=found["files"]))
    elif found["files"]:
        shown.append(say("one" if found["files"] == 1 else "many", files=found["files"]))
    for name, files in (("unsent", found["unsent"]["files"]), ("keys", found["keys"]), ("joined", len(found["joined"]))):
        if files:
            shown.append(say(name + ("One" if files == 1 else "Many"), files=files))
    if found["unrecognized"]:
        shown.append(say("unrecognized", kinds=", ".join(found["unrecognized"])))
    if shown and found["minutes"]:
        shown[0] = say("agedOne" if found["minutes"] == 1 else "agedMany", line=shown[0], minutes=found["minutes"])
    return shown


def languages(node, trail=""):
    """🌐️ Every sentence exists in both languages."""
    if isinstance(node, dict):
        if ("en" in node) != ("de" in node):
            yield trail
        for name, child in node.items():
            yield from languages(child, f"{trail}/{name}")
    elif isinstance(node, list):
        for index, child in enumerate(node):
            yield from languages(child, f"{trail}/{index}")


def main():
    cases = json.loads((MODULE / "🧪️tests/🧫️fixtures/🔣️.json").read_text("utf-8"))["cases"]
    wrong = [f"one language only: {trail}" for trail in languages({"kinds": KINDS, "texts": TEXTS})]
    for case in cases:
        found = reading(case["health"], case["waiting"], case["joined"], case["nowMs"])
        if found != case["reading"]:
            wrong.append(f"{case['name']}: {json.dumps(found, ensure_ascii=False)}")
        for language in ("en", "de"):
            if lines(found, language) != [row[language] for row in case["lines"]]:
                wrong.append(f"{case['name']} ({language}): {lines(found, language)}")
    wrong += [f"a command that confirms: {word}" for word in ("replica confirm", "--discard", "release-set") if word in json.dumps([KINDS, TEXTS])]
    print("\\n".join(wrong) or f"{len(cases)} cases agree")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
''')
files=sorted(str(p.relative_to(stage/'tree')) for p in base.rglob('*') if p.is_file())
json.dump({"version":1,"id":"waiting-decisions-contract","lane":"agent","title":"NOT FOR LANDING YET: files that wait for the person's decision, contract and shared cases before the code","bases":{p:None for p in files},"deletes":[]},open(stage/'stage.json','w'),ensure_ascii=False,indent=1)
print(stage); print(*[(len((os.getcwd()+'/'+p)),p[-50:]) for p in files],sep='\n')
