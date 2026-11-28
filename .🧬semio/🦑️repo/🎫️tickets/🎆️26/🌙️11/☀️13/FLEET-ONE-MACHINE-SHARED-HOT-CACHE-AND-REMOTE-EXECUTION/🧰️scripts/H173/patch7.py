import sys,json,re
exec(open(__file__.rsplit("/",1)[0]+"/patch4.py").read().split("SC=")[0])
p=adopt("🌐️remote-cache/📖️texts/🔣️.json")
d=json.load(open(p,encoding="utf8"));M=d["messages"]
def add(k,en,de):M[k]={"en":en,"de":de}
add("status.text.none","The server reports no retention numbers yet.","Der Server meldet noch keine Aufbewahrungszahlen.")
add("status.text.nothing","none","keine")
add("status.text.puts","Puts of the last {hours} h: {puts} ({bytes}), still stored: {present} ({share} %).","Puts der letzten {hours} h: {puts} ({bytes}), noch gespeichert: {present} ({share} %).")
add("status.text.drops","Drops by reason: {reasons}; median age at drop: {age}.","Abwürfe nach Grund: {reasons}; mittleres Alter beim Abwurf: {age}.")
add("status.text.funded","The budget funds {funded} h of puts (target {target} h at {rate} per hour = {need}; bound {bound}).","Das Budget finanziert {funded} h an Puts (Ziel {target} h bei {rate} pro Stunde = {need}; Grenze {bound}).")
add("status.text.shared","Blobs that the unit cache holds as well, counted once: {bytes}.","Blobs, die der Unit-Cache ebenfalls hält, einmal gezählt: {bytes}.")
add("status.text.warn","Warning: only {share} % of the puts of the last day are still stored (threshold {threshold} %): the cache forgets what it is given.","Warnung: nur {share} % der Puts des letzten Tages sind noch gespeichert (Schwelle {threshold} %): der Cache vergisst, was man ihm gibt.")
add("verify.title","Action results checked against the blob store: {checked} ({directory}).","Aktionsergebnisse gegen den Blob-Speicher geprüft: {checked} ({directory}).")
add("verify.summary","intact {intact}, partial {partial}, dangling {dangling}, repaired {repaired}.","intakt {intact}, teilweise {partial}, hängend {dangling}, repariert {repaired}.")
add("verify.example","damaged: {key}","beschädigt: {key}")
add("verify.cancelled","The check was cancelled.","Die Prüfung wurde abgebrochen.")
json.dump(d,open(p,"w",encoding="utf8"),ensure_ascii=False,indent=2)
edit("🌐️remote-cache/⌨️command/🟦️.ts",[
 ('/** 🔄️ Rotates the signing keys of this machine:','''/** 🔎️ The lines of a verify report in one language, ending with the numbers and listing the damaged examples. */
export function remoteCacheVerifyTextV1(language:RemoteCacheLanguageV1,report:RemoteCacheVerifyReportV1):readonly string[]{
 const t=(key:string,variables:Readonly<Record<string,string|number>>={})=>remoteCacheTextV1(language,key,variables);
 return [t("verify.title",{checked:report.checked,directory:report.directory}),t("verify.summary",report),...report.examples.map(key=>t("verify.example",{key})),...report.cancelled?[t("verify.cancelled")]:[]];
}

/** 🔄️ Rotates the signing keys of this machine:'''),
])
# policy + schema: retention.warnBelowPercent
rel="🔣️policy.json"
pp=adopt(rel);s=open(pp,encoding="utf8").read()
m=re.search(r'"dropLogBytes":\s*(\d+)',s);assert m,"policy dropLogBytes"
s=s[:m.end()]+', "warnBelowPercent": 50'+s[m.end():]
open(pp,"w",encoding="utf8").write(s);json.loads(s)
sp=STAGE+"tree/"+B+"🏃️execution/🧬️schema/🌐️remote-cache.json";t=open(sp,encoding="utf8").read()
a='"consistencyBatch": {\n        "minimum": 0,\n        "type": "integer"\n      }'
t2=re.sub(r'("dropLogBytes": \{[^}]*\})',r'\1,\n          "warnBelowPercent": { "description": "The retained share (percent of the puts of the last 24 h still stored) below which `repo remote-cache status` and the doctor warn. / Der Anteil (Prozent der Puts der letzten 24 h, die noch gespeichert sind), unter dem `repo remote-cache status` und der Doctor warnen.", "type": "integer", "minimum": 0, "maximum": 100 }',t,count=1)
assert t2!=t,"schema warn"
t2=re.sub(r'("required": \["minimumAgeSeconds", "targetHours", "consistencyBatch", "dropLogBytes")\]',r'\1, "warnBelowPercent"]',t2,count=1)
open(sp,"w",encoding="utf8").write(t2);json.loads(t2);print("ok")
