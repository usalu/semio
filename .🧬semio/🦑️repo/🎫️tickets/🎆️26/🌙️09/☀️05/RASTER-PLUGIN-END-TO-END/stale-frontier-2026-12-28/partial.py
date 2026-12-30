import sys
F=sys.argv[1]+"/🧰️framework/"
def sub(p,a,b):
    s=open(F+p).read(); assert s.count(a)==1,(p[-50:],a[:60],s.count(a)); open(F+p,'w').write(s.replace(a,b))
EN="Only part of this action was applied because the document changed — check the result."
DE="Weil sich das Dokument geändert hat, wurde diese Aktion nur teilweise angewendet — bitte das Ergebnis prüfen."
C="interactive-job.partially-applied"
H="🔨️modules/🎠️kernel/📜️history/🦀️.rs"
sub(H,'    ("interactive-job.stale", ',f'    ("{C}", "{EN}", "{DE}"),\n    ("interactive-job.stale", ')
sub("🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json",'    {\n      "code": "interactive-job.stale",',f'    {{\n      "code": "{C}",\n      "en": "{EN}",\n      "de": "{DE}"\n    }},\n    {{\n      "code": "interactive-job.stale",')
L="🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts"
s=open(F+L).read(); i=s.index('  { code: "interactive-job.stale",'); open(F+L,'w').write(s[:i]+f'  {{ code: "{C}", en: "{EN}", de: "{DE}" }},\n'+s[i:])
T="🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
sub(T,'        self.end_publication(mounted, cx, "interactive-job.stale", message)\n','''        let landed = mounted.published_artifact || mounted.published_config || mounted.published_window_config;
        self.end_publication(mounted, cx, if landed { "interactive-job.partially-applied" } else { "interactive-job.stale" }, message)
''')
