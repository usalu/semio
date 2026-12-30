"""📄️ Writes for-the-user-m22-2026-12-30.md from the sorted unsent texts of m22: conflicts and texts without a near older version, by theme, with a recommendation by rule. Usage: python3 -I m22-page.py"""
import collections,csv,json,os,re,time
C=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/.local/share/semio/");S={x["path"]:x for x in json.load(open(L+"m22-sorted.json"))};by=json.load(open(L+"m22-live-by.json"));R=[x for x in csv.DictReader(open(C+"/unsent/m22.tsv"),delimiter="\t") if x["state"] in("conflict","no-base")]
T=[("Forms","Formulare","📋️forms/"),("Build receipts","Bau-Belege","🧾️store/"),("Replay and archive","Wiederholung und Archiv","replay|archive|transition-|strict-witness"),("Repo tools","Repo-Werkzeuge","🦑️repo/|🏃️process/"),("Tables and xlsx","Tabellen und xlsx","🗄️stdio/"),("Shell and views","Oberfläche und Ansichten","📺️renderer/|🖱️ui/"),("Store, plugins, build","Speicher, Plugins, Bau",".")]
def advise(p,x,t):
    n=x["own lines live lacks"];n=int(n) if n else None;later=by[p][1]*1000>S[p]["time"]
    if t=="Forms":return "again" if p.endswith((".sqlite",".semio")) else "m22"
    if t=="Build receipts" or n==0:return "live"
    if t=="Replay and archive" and later:return "live"
    if t=="Repo tools" and x["written there"][:2] in("26","27"):return "live"
    if n is not None and n<=5:return "we"
    return "look"
G=collections.defaultdict(list)
for x in R:t=next(a for a,_,q in T if re.search(q,x["path"]));G[t].append((advise(x["path"],x,t),x))
say={"m22":("keep m22's","m22 behalten"),"live":("keep the shared one","gemeinsame behalten"),"look":("please look","bitte ansehen"),"we":("we join it","wir führen zusammen"),"again":("build again","neu bauen")};n=collections.Counter(a for v in G.values() for a,_ in v)
o=[f"# g1-m22: {len(R)} files with two versions / {len(R)} Dateien mit zwei Fassungen",f"\n30 December 2026, {time.strftime('%H:%M')}. g1-m22 has not sent anything since the night of 29 December, so these files exist in two versions: one there, one shared by all other machines. **Nothing is lost:** both versions of each file are saved. Nothing on g1-m22 was changed. The recommendations follow simple rules (dates, number of lines); nobody has read every file.",f"\ng1-m22 hat seit der Nacht zum 29. Dezember nichts gesendet, deshalb gibt es diese Dateien in zwei Fassungen: eine dort, eine gemeinsame auf allen anderen Maschinen. **Nichts ist verloren:** Beide Fassungen jeder Datei sind gesichert. Auf g1-m22 wurde nichts geändert. Die Empfehlungen folgen einfachen Regeln (Datum, Zahl der Zeilen); niemand hat jede Datei gelesen.\n",f"**Your part / Ihr Teil:** {n['look']} files to look at / Dateien zum Ansehen. For the others a yes to the table is enough / Für die übrigen genügt ein Ja zur Tabelle.\n","| Area / Bereich | Files / Dateien | Recommendation / Empfehlung |","|---|---|---|"]
for a,d,_ in T:
    if G[a]:c=collections.Counter(k for k,_ in G[a]);o.append(f"| {a} / {d} | {len(G[a])} | "+"; ".join(f"{v} {say[k][0]} / {say[k][1]}" for k,v in c.most_common())+" |")
o+=["\n**Why / Warum**\n","- *Forms:* made on g1-m22, so its version is the newer work / dort gemacht, also ist seine Fassung die neuere Arbeit. Two built files are made again / Zwei gebaute Dateien werden neu erzeugt.","- *Replay and archive:* the shared version is later than m22's and comes from another machine / Die gemeinsame Fassung ist jünger als die von m22 und kommt von einer anderen Maschine.","- *Repo tools:* m22's are from 26 and 27 December, and all machines work with the shared ones / Die von m22 sind vom 26. und 27. Dezember, und alle Maschinen arbeiten mit den gemeinsamen.","- *We join it:* five lines or fewer are missing in the shared version / In der gemeinsamen Fassung fehlen höchstens fünf Zeilen.\n","## Details\n","Lines = lines written on m22 that the shared version does not have (empty: not comparable) / Zeilen = auf m22 geschriebene Zeilen, die der gemeinsamen Fassung fehlen (leer: nicht vergleichbar).\n"]
for a,d,_ in T:
    if not G[a]:continue
    o+=[f"### {a} / {d}\n","| Recommendation / Empfehlung | Lines / Zeilen | m22 | Shared / Gemeinsam | File / Datei |","|---|---|---|---|---|"]
    for k,x in sorted(G[a],key=lambda y:(["look","m22","we","again","live"].index(y[0]),y[1]["path"])):
        w,t=by[x["path"]];o.append(f"| {say[k][0]} / {say[k][1]} | {x['own lines live lacks']} | {x['written there']} | {time.strftime('%d %b %H:%M',time.localtime(t))+', '+w if t else 'older / älter'} | `{x['path']}` |")
    o.append("")
open(C+"/for-the-user-m22-2026-12-30.md","w").write("\n".join(o)+"\n");print(dict(n));[print(a,dict(collections.Counter(k for k,_ in G[a]))) for a,_,_ in T]
