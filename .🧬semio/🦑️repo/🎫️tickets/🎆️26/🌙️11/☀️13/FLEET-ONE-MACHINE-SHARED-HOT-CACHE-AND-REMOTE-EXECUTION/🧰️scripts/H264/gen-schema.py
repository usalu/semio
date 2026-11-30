import json,sys
path=sys.argv[1]
d=json.load(open(path,encoding="utf-8"))
df=d["definitions"]
policy=df["Policy"]["const"]
policy["maximumKeptItems"]=200
leaked=policy["leakedImages"]
leaked["cacheDirectory"]=".cache"
leaked["declaredDirectories"]=["b"]
item={"type":"object","additionalProperties":False,"required":["path","bytes","reason"],"properties":{"path":{"type":"string","maxLength":300},"bytes":{"type":"integer","minimum":0},"reason":{"type":"string","maxLength":60}}}
df["ClassRow"]["properties"]["keptItems"]={"type":"array","maxItems":200,"items":item}
m=df["Messages"]["const"]["messages"]
for key in("reason.mounted","refusal.dry-run-unmeasurable"):m.pop(key,None)
def put(key,en,de):m[key]={"en":en,"de":de}
put("reason.attached-creator-gone","attached, its creating process is gone and nothing else holds it","angehängt, der erzeugende Prozess ist beendet und nichts sonst hält es")
put("reason.attached-foreign-aged","attached, unchanged for longer than the age limit and nothing else holds it","angehängt, länger unverändert als die Altersgrenze und nichts sonst hält es")
put("reason.detach-failed","it is attached and could not be detached","es ist angehängt und ließ sich nicht abhängen")
put("reason.open-ticket","its ticket is open and the folder is not big and long idle","das Ticket ist offen und der Ordner ist nicht groß und lange ungenutzt")
put("reason.unknown-ticket","its ticket has no readable manifest","das Ticket hat kein lesbares Manifest")
put("reason.held","a live process works on it","ein laufender Prozess arbeitet daran")
put("reason.holders-unknown","the live processes could not be determined","die laufenden Prozesse ließen sich nicht bestimmen")
put("reason.recent","something was written there too recently","dort wurde zu kürzlich geschrieben")
put("reason.age","idle for at least the idle limit","mindestens so lange ruhend wie die Ruhegrenze")
put("reason.big","big and idle for the shorter limit of big folders","groß und ruhend seit der kürzeren Grenze für große Ordner")
put("reason.pressure","the volume is short of space and the folder is idle for the pressure limit","das Volume ist knapp und der Ordner ruht seit der Knappheitsgrenze")
put("reason.open-pressure","its ticket is open, the folder is big, long idle and held by no process","das Ticket ist offen, der Ordner ist groß, lange ungenutzt und von keinem Prozess belegt")
put("reason.aged","older than the overlay age limit","älter als die Altersgrenze für Overlays")
put("reason.absent","already gone","schon verschwunden")
put("reason.name","its name is not a clean name","sein Name ist kein Aufräum-Name")
put("reason.protected","it holds the checkout or the store","es enthält den Checkout oder den Speicher")
put("item.kept","Kept {path}: {bytes} ({reason}).","{path} behalten: {bytes} ({reason}).")
put("item.kept-more","{count} more kept items are not listed; the counts above are complete.","{count} weitere behaltene Einträge sind nicht aufgelistet; die Zahlen oben sind vollständig.")
put("item.scan-roots","Looked for images in {count} folders: {roots}.","Nach Images gesucht in {count} Ordnern: {roots}.")
put("item.detach","Detached {path} ({devices}).","{path} abgehängt ({devices}).")
json.dump(d,open(path,"w",encoding="utf-8"),ensure_ascii=False,indent=1)
open(path,"a").write("\n")
