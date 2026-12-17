import json,subprocess,os,sys
ROOT='/Users/ueli/Documents/semio'
F='🧰️framework/'
SW=F+'🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/'
LB=F+'🛍️products/🦑️repo/🔨️modules/📚️library/'
PR=F+'🔨️modules/🏃️process/'
RL=F+'🔨️modules/⚙️runtime/🗣️language/'
def head(p):
    out=subprocess.run(['git','-C',ROOT,'show','HEAD:'+p],capture_output=True,text=True).stdout
    return out or subprocess.run(['git','-C',ROOT,'show','HEAD:'+p.replace('🔁️replica/⚙️engine/🚧️faults','📒️journal/🚧️faults')],capture_output=True,text=True).stdout
def cur(p): return open(ROOT+'/'+p,encoding='utf-8').read()
def span(t,a,b,inc=True):
    if a not in t or b not in t[t.index(a):]: raise SystemExit('MISSING '+repr(a[:50])+' / '+repr(b[:30])+' len '+str(len(t)))
    i=t.index(a); j=t.index(b,i)+(len(b) if inc else 0); return t[i:j]
pairs=[]
def add(f,old,new): pairs.append({'file':f,'old':old,'new':new})
def both(f,a_old,b_old,a_new,b_new):
    print(f[-60:])
    add(f,span(head(f),a_old,b_old),span(cur(f),a_new,b_new))
for f,a_old,b_old,a_new,b_new in [
 (SW+'📒️journal/🚧️faults/🦀️.rs','        MESSAGES[format!("fault.{}", fault.kind)]','.replace("{after}", &after)','        let byte = fault.byte','&key, &values)'),
 (SW+'🔁️replica/⚙️engine/🚧️faults/🦀️.rs','        MESSAGES[format!("fault.{}", fault.kind)]','.replace("{after}", &after)','        let byte = fault.byte','&key, &values)'),
 (SW+'🔁️replica/🧯️delete-breaker/🦀️.rs','    let message = MESSAGES[key]','    out\n}\n','    let shown: Vec','&shown)\n}\n'),
 (SW+'🔁️replica/🧵️module-hold/🦀️.rs','    let message = MESSAGES[key]','    out\n}\n','    let shown: Vec','&shown)\n}\n'),
 (SW+'🔁️replica/↩️undo/🦀️.rs','    serde_json::from_str::<Value>(TEXTS).expect("undo texts")["messages"]','.to_owned()\n','    let texts = serde_json','key, &[])\n'),
 (SW+'🔁️replica/🧩️converge/🦀️.rs','        let mut message = DEFINITIONS','        message\n','        let shown: Vec','&shown)\n'),
 (SW+'🔁️replica/🏃️daemon/🦀️.rs','        let mut text = MESSAGES[key]','        text\n','        let shown: Vec','&shown)\n'),
 (SW+'🔁️replica/🏃️daemon/🌿️git-glue/🦀️.rs','        let mut text = MESSAGES[key]','        text\n','        let shown: Vec','&shown)\n'),
 (SW+'🔁️replica/🏃️daemon/🛟️supervise/🦀️.rs','    let say = |language: &str| { let mut text = MESSAGES[key]','text };','    let say = |language: &str| { let shown','&shown) };'),
 (PR+'🏗️build/📜️run-record/🦀️.rs','    ["en","de"].map(|language| text(&messages[language]).replace("{kind}"','.join(" / ")','    let kind_key','.join(" / ")'),
 (PR+'🏗️build/📜️run-record/🦀️.rs','    let line = ["en","de"].map(|language| text(&messages["run.abandoned"]','.join(" / ");','    let reason_key','.join(" / ");'),
 (PR+'🏗️build/📜️run-record/🪦️warden-note/🦀️.rs','.replace("{detail}", text(&words[language]))','text(&words[language]))','.replace("{detail}", &detail(','shown("trigger")))'),
 (LB+'🏗️build/🦀️rust-change/⌨️command/🦀️.rs','    let mut template = TEXT["messages"]','unwrap_or(key);','    let Some(mut template)','return semio_framework_runtime_language::fallback(key, values);\n    };'),
 (LB+'🏗️build/🦀️test-rust/⌨️command/🦀️.rs','    let mut line = POLICY["texts"]','    line\n','    semio_framework_runtime_language::render(POLICY','fields)\n'),
 (LB+'🏗️build/🧩️units/🏃️engine/🦀️.rs','    POLICY["messages"]["texts"][status]','"{dependency}",diagnostics)','    semio_framework_runtime_language::render(POLICY','("dependency",diagnostics)])'),
 (LB+'🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs','        let template = messages[name][language].as_str().unwrap_or(name);\n','        let template = messages[name][language].as_str().unwrap_or(name);\n','        let Some(template) = messages[name]','Vec<_>>());\n        };\n'),
]:
    both(f,a_old,b_old,a_new,b_new)
f=PR+'🏗️build/📜️run-record/🦀️.rs'
add(f,'use serde_json::{json, Value};','use semio_framework_runtime_language as language_text;\nuse serde_json::{json, Value};')
pairs.sort(key=lambda p:0)
f=PR+'🏗️build/📜️run-record/🪦️warden-note/🦀️.rs'
add(f,'/// 🗣️ The note in English, then German','fn detail(words: &Value, language: &str, trigger: &str) -> String {\n    words[language].as_str().map_or_else(|| { semio_framework_runtime_language::report("unknown-key", "run.warden-trigger"); semio_framework_runtime_language::fallback("run.warden-trigger", &[("trigger", trigger)]) }, str::to_owned)\n}\n\n/// 🗣️ The note in English, then German')
rl=RL+'🦀️.rs'; c=cur(rl); h=head(rl)
add(rl,'\n\n/// 🌐️ Selects an offered host language', c[c.index('\nconst FINDINGS_LIMIT'):c.index('\n\n/// 🌐️ Selects an offered host language')]+'\n\n/// 🌐️ Selects an offered host language')
ti=c.index('    #[test]\n    fn fallback_and_render'); tj=c.index('    #[test]\n    fn host_language_ignores')
add(rl,'    #[test]\n    fn host_language_ignores',c[ti:tj]+'    #[test]\n    fn host_language_ignores')
# cargo manifests
LANG=ROOT+'/'+RL+'📦️packages/🦀️rust'
crates=[SW+'📒️journal',SW+'🔁️replica/⚙️engine',SW+'🔁️replica/↩️undo',SW+'🔁️replica/🧯️delete-breaker',SW+'🔁️replica/🧩️converge',SW+'🔁️replica/🏃️daemon',SW+'🔁️replica/🛬️materialise',LB+'🏗️build/🦀️rust-change/⌨️command',LB+'🏗️build/🧩️units/🏃️exec',LB+'🏃️process/🦀️cargo/🛤️native/🛤️lanes']
for c_ in crates:
    cp=c_+'/📦️packages/🦀️rust'
    line='semio-framework-runtime-language = { path = "%s" }\n'%os.path.relpath(LANG,ROOT+'/'+cp)
    add(cp+'/Cargo.toml','[dependencies]\n','[dependencies]\n'+line)
cp=PR+'🏗️build/📜️run-record/📦️packages/🦀️rust/Cargo.toml'
add(cp,'machine_state = ','semio-framework-runtime-language = { path = "../../../../../⚙️runtime/🗣️language/📦️packages/🦀️rust" }\nmachine_state = ')
json.dump(pairs,open(os.path.dirname(os.path.abspath(__file__))+'/pairs.json','w',encoding='utf-8'),ensure_ascii=False,indent=1)
print(len(pairs))
