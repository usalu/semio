import sys,os,re
B=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
H=B+"🏛️ShellHost/📣️replay-refusal/🟦️.ts"
skipped=[]
def fix(p,pairs):
    f=B+p
    if not os.path.exists(f): skipped.append(p); return
    s=open(f).read()
    for a,b in pairs:
        if s.count(a)!=1: skipped.append(p+" :: "+a[:60]); return
        s=s.replace(a,b)
    if not re.search(r'import \{[^}]*localizedLabelTextV1[^}]*\} from',s):
        rel=os.path.relpath(H,os.path.dirname(f)); rel=rel if rel.startswith(".") else "./"+rel
        m=re.search(r"^import ",s,re.M)
        i=m.start() if m else (s.index("*/\n")+3 if s.lstrip().startswith("/**") else 0)
        s=s[:i]+f'import {{ localizedLabelTextV1 }} from "{rel}";\n'+s[i:]
    open(f,'w').write(s)
def both(expr): return f"localizedLabelTextV1({expr}, locale)"
fix("🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts",[('return locale.toLowerCase().startsWith("de") ? "Größer als 32 MiB und damit hier nicht wieder zu öffnen; andere Programme können sie lesen." : "Larger than 32 MiB, so it cannot be opened again here; other programs can read it.";',
 'return localizedLabelTextV1({ en: "Larger than 32 MiB, so it cannot be opened again here; other programs can read it.", de: "Größer als 32 MiB und damit hier nicht wieder zu öffnen; andere Programme können sie lesen." }, locale);')])
fix("🏛️ShellHost/⚡️host-effects/🛟️document-recovery/🟦️.ts",[('''  const german = locale.startsWith("de");
  const time = new Intl.DateTimeFormat(german ? "de-DE" : "en-GB", { hour: "2-digit", minute: "2-digit" }).format(at);
  return german ? `Die letzte Änderung konnte nicht wiederhergestellt werden (${time}). Alles davor ist wiederhergestellt.` : `The last change could not be restored (${time}). Everything before it was.`;''',
'''  const time = (language: string) => new Intl.DateTimeFormat(language, { hour: "2-digit", minute: "2-digit" }).format(at);
  return localizedLabelTextV1({ en: `The last change could not be restored (${time("en-GB")}). Everything before it was.`, de: `Die letzte Änderung konnte nicht wiederhergestellt werden (${time("de-DE")}). Alles davor ist wiederhergestellt.` }, locale);''')])
fix("🏛️ShellHost/⏳️creation-progress/🟦️.ts",[('const text = (label: Readonly<{ en: string; de: string }>, locale: string): string => (locale.startsWith("de") ? label.de : label.en);',
 'const text = (label: Readonly<{ en: string; de: string }>, locale: string): string => localizedLabelTextV1(label, locale);')])
fix("📚️DocumentLibrary/💾️save-state/🟦️.tsx",[('  const language = locale.toLowerCase().startsWith("de") ? "de" : "en";\n','  const stored = (key: Parameters<typeof browserStoreTextV1>[1]) => localizedLabelTextV1({ en: browserStoreTextV1("en", key), de: browserStoreTextV1("de", key) }, locale);\n'),
 ('browserStoreTextV1(language, "follower")','stored("follower")'),('browserStoreTextV1(language, unsaved ? "saving" : "saved")','stored(unsaved ? "saving" : "saved")')])
for p,name,ex in [("📚️DocumentLibrary/🪤️stuck-program/🟦️.ts",None,None),("📚️DocumentLibrary/🧱️storage-limit/🟦️.ts",None,None)]:
    fix(p,[('contract.texts[text][locale.toLowerCase().startsWith("de") ? "de" : "en"]','localizedLabelTextV1(contract.texts[text], locale)')])
fix("🛠️ShellHelpers/🔗️launch-link/🟦️.ts",[('return NOTICES[locale.startsWith("de") ? "de" : "en"][notice];','return localizedLabelTextV1({ en: NOTICES.en[notice], de: NOTICES.de[notice] }, locale);')])
fix("🛠️ShellHelpers/🔤️notice-words/🟦️.ts",[('''  const language = locale.startsWith("de") ? "de" : "en";
  return wordsOf(value, terminology, language, 0) || contract.unworded[language];''','''  const written = (language: "en" | "de") => wordsOf(value, terminology, language, 0) || contract.unworded[language];
  return localizedLabelTextV1({ en: written("en"), de: written("de") }, locale);''')])
fix("🛠️ShellHelpers/🧊️static-site/🟦️.ts",[('''  return locale.startsWith("de")
    ? "Diese Website speichert Dokumente nur in diesem Browser und kann sie nicht teilen. Mit „Dokument exportieren“ sicherst du eine Kopie als Datei."
    : "This website keeps documents only in this browser and cannot share them. Use “Export Document” to keep a copy as a file.";''','''  return localizedLabelTextV1({ en: "This website keeps documents only in this browser and cannot share them. Use “Export Document” to keep a copy as a file.", de: "Diese Website speichert Dokumente nur in diesem Browser und kann sie nicht teilen. Mit „Dokument exportieren“ sicherst du eine Kopie als Datei." }, locale);''')])
f=B+"🛠️ShellHelpers/📐️picture-limit/🟦️.ts"
if os.path.exists(f):
    s=open(f).read()
    a='  const language = locale.toLowerCase().startsWith("de") ? "de" : "en";\n'
    if s.count(a)==1:
        i=s.index(a); j=s.index("\n}\n",i)
        body=s[i+len(a):j]
        k=body.index("  return {\n")
        inner=body.replace(a,"")
        new='  const written = (language: "en" | "de") => {\n'+"".join("  "+l+"\n" if l else "\n" for l in inner.split("\n"))+'  };\n  const en = written("en"), de = written("de");\n  return { told: localizedLabelTextV1({ en: en.told, de: de.told }, locale), offer: localizedLabelTextV1({ en: en.offer, de: de.offer }, locale) };'
        s=s[:i]+new+s[j:]
        open(f,'w').write(s); fix("🛠️ShellHelpers/📐️picture-limit/🟦️.ts",[])
    else: skipped.append("picture-limit")
fix("🎁️sample-offer/🟦️.tsx",[('''  const words = WORDS[locale === "de" ? "de" : "en"];
  const language = locale === "de" ? "de" : "en";
''','''  const words = localizedTextsV1(WORDS, locale);
  const language = locale;
''')])
f=B+"🎁️sample-offer/🟦️.tsx"
if os.path.exists(f):
    s=open(f).read().replace('import { localizedLabelTextV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";','import { localizedLabelTextV1, localizedTextsV1 } from "../🏛️ShellHost/📣️replay-refusal/🟦️.ts";')
    s=s.replace("  const language = locale;\n","").replace("sample.title[language]","localizedLabelTextV1(sample.title, locale)").replace("sample.detail[language]","localizedLabelTextV1(sample.detail, locale)"); open(f,'w').write(s)
    if "[language]" in s or "(language" in s: print("sample-offer still uses language")
p="🏛️ShellHost/🧯️interrupted-runs/🪟️band/🟦️.tsx"
fix(p,[('locale: "en" | "de"; onRestart','locale: string; onRestart'),('const texts = INTERRUPTED_RUN_TEXTS[props.locale];','''const { en, de } = INTERRUPTED_RUN_TEXTS;
  const word = (english: string, german: string) => localizedLabelTextV1({ en: english, de: german }, props.locale);
  const texts = { label: word(en.label, de.label), message: (run: string) => word(en.message(run), de.message(run)), restart: word(en.restart, de.restart), dismiss: word(en.dismiss, de.dismiss) };''')])
fix_host=B+"🏛️ShellHost/🟦️.tsx"
s=open(fix_host).read(); a='locale={uiLocale === "de" ? "de" : "en"}\n                        onRestart={interruptedRun'
if s.count(a)==1: open(fix_host,'w').write(s.replace(a,'locale={uiLocale}\n                        onRestart={interruptedRun'))
else: skipped.append("host band locale")
fix("📚️DocumentLibrary/🧱️unreadable-document/🟦️.tsx",[('RETENTION_TEXTS.understood[locale.toLowerCase().startsWith("de") ? "de" : "en"]','localizedLabelTextV1(RETENTION_TEXTS.understood, locale)')]) if os.path.exists(B+"📚️DocumentLibrary/🧱️unreadable-document/🟦️.tsx") else None
print("skipped:",skipped)
