import glob, os, re, sys
R = glob.glob("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library")[0]
RUNTIME = glob.glob("🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts")[0] if glob.glob("🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts") else None
RUNTIME = "🧰️framework/🔨️modules/⚙️runtime/🗣️language/🟦️.ts"
CATALOG = "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts"
assert os.path.exists(RUNTIME) and os.path.exists(CATALOG)

def rel(frm, to):
    r = os.path.relpath(to, os.path.dirname(frm))
    return r if r.startswith(".") else "./" + r

def ensure_import(path, s, name, target):
    spec = rel(path, target)
    for m in re.finditer(r'^import\s+(?!type\b)\{([^}]*)\}\s*from\s*["\']([^"\']+)["\'];?[ \t]*$', s, re.M):
        if os.path.normpath(os.path.join(os.path.dirname(path), m.group(2))) == os.path.normpath(target):
            have = [x.strip() for x in m.group(1).split(",") if x.strip()]
            if name in have: return s
            return s[:m.start()] + m.group(0).replace(m.group(1), " " + ", ".join(have + [name]) + " ") + s[m.end():]
    last = None
    for m in re.finditer(r'^import\b[\s\S]*?\bfrom\s*["\'][^"\']+["\'](?:\s+with\s*\{[^}]*\})?;?[ \t]*$', s, re.M): last = m
    line = f'import {{ {name} }} from "{spec}";'
    if last is None: return line + "\n" + s
    return s[:last.end()] + "\n" + line + s[last.end():]

def edit(rel_path, pairs, imports=()):
    matches = glob.glob(R + "/" + rel_path)
    assert len(matches) == 1, rel_path
    path = matches[0]
    s = open(path).read()
    for old, new, *count in pairs:
        n = s.count(old)
        want = count[0] if count else 1
        assert n == want, (rel_path, old[:60], n, want)
        s = s.replace(old, new)
    for name, target in imports: s = ensure_import(path, s, name, target)
    open(path, "w").write(s)

RES = ("resolveLanguageV1", RUNTIME)
CAT = ("CATALOG_LANGUAGES_V1", CATALOG)
RL = "resolveLanguageV1(CATALOG_LANGUAGES_V1,[],{})"

edit("⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts", [("languages.length===1?languages[0]:undefined", "languages.length===1?languages.at(0):undefined")])
edit("🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🟦️.ts", [('language:context.environment.SEMIO_LANGUAGE==="de"?"de":"en"', "language:" + RL.format("context.environment") + ".language")], [RES, CAT])
edit("🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts", [('[P.languageEnvironment]:environment[P.languageEnvironment]??"en"', "[P.languageEnvironment]:" + RL.format("environment") + ".language")], [RES, CAT])
edit("🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts", [('language:context.language??"en"', 'language:context.language??"both"', 4)])
SAY_OLD = "text[languages[0]]??Object.values(text)[0]"; SAY_NEW = 'Object.values(text).join("\\n")'
edit("🏗️build/🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs", [(SAY_OLD, SAY_NEW)])
edit("🏗️build/🏡️resident/⌨️command/🌐️host/🟨️.mjs", [(SAY_OLD, SAY_NEW), ('error.notice(languages[0]??"en")', 'languages.map(language=>error.notice(language)).join("\\n")')])
edit("🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs", [('Texts.const[language==="de"?"de":"en"][key]', "Texts.const[language][key]"), ('const selected=language==="de"?"de":"en",text=(key,fields)=>renderTextV1(key,fields,[selected])[selected];', "const text=(key,fields)=>renderTextV1(key,fields,[language])[language];")])
edit("🏗️build/🏥️compile-health/🏃️round/🟦️.ts", [
  ('const say=(key:Parameters<typeof healthTextV1>[1],values:Record<string,string|number>={})=>{for(const language of languages)notice(healthTextV1(language,key,values));};', 'const say=(key:Parameters<typeof healthTextV1>[1],values:Record<string,string|number>|((language:"en"|"de")=>Record<string,string|number>)={})=>{for(const language of languages)notice(healthTextV1(language,key,typeof values==="function"?values(language):values));};'),
  ('say("round.demand",{revision:revision.id,jobs:plan.length,mine:share.mine.length,family:request.family===undefined?"":healthTextV1(languages[0]??"en","round.family",{family:request.family})});', 'say("round.demand",language=>({revision:revision.id,jobs:plan.length,mine:share.mine.length,family:request.family===undefined?"":healthTextV1(language,"round.family",{family:request.family})}));')])
edit("🏗️build/📏️incremental/🏎️bench/🛰️fleet/🏃️runner/🟦️.ts", [('SEMIO_LANGUAGE:process.env.SEMIO_LANGUAGE??"en"', "SEMIO_LANGUAGE:" + RL.format("process.env") + ".language")], [RES, CAT])
edit("🏗️build/🔒️leases/⌨️command/🟦️.ts", [('const language=environment.SEMIO_LANGUAGE==="de"?"de":"en";', "const language=" + RL.format("environment").replace("[]", "args") + ".language;")], [RES, CAT])
TERN = re.compile(r'\[language\s*===\s*"de"\s*\?\s*"de"\s*:\s*"en"\]')
for p in ["📋️present", "📥️take", "🔭️look-queue", "🔱️warm"]:
    f = glob.glob(R + f"/🏗️build/🕸️graph/📥️inference/📦️project-nodes/{p}/🟨️.mjs")[0]
    s = open(f).read(); s2 = TERN.sub("[language]", s); assert s != s2; open(f, "w").write(s2)
f = glob.glob(R + "/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs")[0]
s = open(f).read(); s2 = re.sub(r'\[language\s*===?\s*"de"\s*\?\s*"de"\s*:\s*"en"\]', "[language]", s); assert s != s2; open(f, "w").write(s2)
edit("🏗️build/🕸️graph/📥️inference/🔖️stamps/🟨️.mjs", [('language = process.env.SEMIO_LANGUAGE === "de" ? "de" : "en"', "language = " + RL.format("process.env") + ".language")], [RES, CAT])
edit("🏗️build/🕸️graph/📥️load/🤝️selected-exchange/🔌️attempt/🟦️.ts", [('const language=environment.SEMIO_LANGUAGE==="de"?"de":"en",', "const language=" + RL.format("environment") + ".language,")], [RES, CAT])
edit("🏗️build/🗄️cas/⌨️command/🟦️.ts", [('language=(flags.find(flag=>flag.startsWith("--lang="))?.slice(7)??"en") as "en"|"de",', "language=" + RL.format("context.environment").replace("[]", "flags") + ".language,"), ('\n if(language!=="en"&&language!=="de")throw refuseBuildV1("invalid","cas.language-en-or-de-required");', "")], [RES, CAT])
edit("🏗️build/🚉️land/🔬️gates/🟦️.ts", [('language=request.language??"en"', "language=request.language??" + RL.format("process.env") + ".language")], [RES, CAT])
edit("🏗️build/🧹️cache-gc/⌨️command/🟦️.ts", [('language==="de"?"de":"en",ports.signal', "language,ports.signal")])
edit("🏗️build/🪪️graph-state/📦️project-records/🟦️.ts", [('language=(input.environment.SEMIO_LANGUAGE==="de"?"de":"en") as "en"|"de"', "language=" + RL.format("input.environment") + ".language")], [RES, CAT])
edit("🧪️testing/🔬️slice-lab/📜️script.ts", [('language=option("lang")==="de"?"de":"en"', "language=" + RL.format("process.env").replace("[]", "argv") + ".language")], [RES, CAT])
print("ok")
