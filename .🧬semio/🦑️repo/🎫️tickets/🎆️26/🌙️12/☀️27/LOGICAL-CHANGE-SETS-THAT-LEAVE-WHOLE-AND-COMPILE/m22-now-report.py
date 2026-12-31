"""📝️ Writes m22-now-2026-12-30.md from <work>/classes.json, held.json, saved.json and importers.json and the m22-now stages, after asking once more whether every base still is live. Lands nothing; writes only that report.
Usage: python3 -I m22-now-report.py <work folder>"""
import collections,glob,hashlib,json,os,re,sys,time
W=sys.argv[1].rstrip("/")+"/";L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";HERE=os.path.dirname(os.path.abspath(__file__))+"/"
load=lambda f:json.load(open(f));C=load(W+"classes.json");held=load(W+"held.json");saved=load(W+"saved.json");imp=load(W+"importers.json");srt={r["path"]:r for r in load(L+"m22-sorted.json")}
sha=lambda p:hashlib.sha256(open(R+p,"rb").read()).hexdigest() if os.path.isfile(R+p) else None
when=lambda ms:time.strftime("%d %b %H:%M",time.localtime(ms/1000)) if ms else "-";h8=lambda s:s[:8] if s else "-"
TEST=re.compile(r"🧪️|\.(test|spec)\.|[-_]test\.rs$");merged=load(W+"merged.json");left={p for p,r in srt.items() if r["state"] in("conflict","join-in-doubt","no-base")}
bad={p for p,r in C.items() if r["class"]=="c"}|set(held)|left
def crate(p):
    d=os.path.dirname(p)
    while d:
        for m in(d+"/📦️packages/🦀️rust/Cargo.toml",d+"/Cargo.toml"):
            if os.path.isfile(R+m):
                n=re.search(r'\[package\][^\[]*?\bname\s*=\s*"([^"]+)"',open(R+m,encoding="utf8").read())
                if n:return n[1]
        d=os.path.dirname(d)
S=[]
for d in glob.glob(L+"m22-now-*-stage"):
    b=load(d+"/stage.json")["bases"];name=os.path.basename(d)
    live_imp=[i for i,t in imp.items() if i not in b and any(x in b for x in t)]
    ts=sorted({p for p in list(b)+live_imp if re.search(r"\.(ts|tsx)$",p) and TEST.search(p)})
    crates=collections.defaultdict(set)
    for p in list(b)+live_imp:
        if p.endswith((".rs",".toml")) or (p in b and "🦀️" in p):
            c=crate(p)
            if c:crates[c].add(p)
    prod=[p for p,v in b.items() if v is not None and not TEST.search(p)];rs=[p for p in b if p.endswith((".rs",".toml"))]
    dirs={os.path.dirname(p) for p in b};near=sorted(x for x in bad if os.path.dirname(x) in dirs or os.path.dirname(os.path.dirname(os.path.dirname(x))) in dirs)
    moved=[p for p,v in b.items() if sha(p)!=v]
    S.append({"name":name,"n":len(b),"new":sum(v is None for v in b.values()),"edit":sum(v is not None for v in b.values()),"prod":len(prod),"rs":len(rs),"ts":ts,"crates":sorted(crates),"near":near,"moved":moved,"took":sorted(p for p in b if C[p]["m22-took-live"]),"b":b})
ORDER="rest dev lowpoly canvas packs playbook pixels stdio sequence fem vcs flow spr app-channel replication store merged ui renderer plugin forms infinite manifest".split();nr=lambda s:ORDER.index(s["name"][8:-6])+1
S.sort(key=nr)
UNDONE=load(L+"m22-now-UNDONE-THERE/undone.json")["files"];bad|=set(UNDONE)
PROMOTE=dict(re.findall(r"^EXIT (\S+) (\d+)$",open(W+"promote.log").read(),re.M))
RUST={"lowpoly":"not compiled: the new test file is mounted nowhere",
"playbook":"**FAILS alone**: `PlaybookBlockScore` gains two fields; 4 live literals in forms files lack them (only the forms stage has the new ones)",
"stdio":"proven by reading","sequence":"proven by reading","fem":"proven by reading","flow":"proven by reading",
"vcs":"**FAILS (tests)**: `replacements-tests.rs` is mounted by the companion crate and reads the private field `mutation_stamp`; the library names resolve",
"spr":"**FAILS alone**: `CapturedInputGeneration` is defined only by the plugin stage",
"replication":"not compiled: the new test file is mounted nowhere",
"store":"**FAILS**: removes `ReplayOrdinaryAdmission::ready_work`, which live's `transition-candidate.rs` calls",
"merged":"**FAILS alone**: `CapturedWindowConfigPack` is defined only by the plugin stage",
"ui":"**FAILS**: `UI_UTC_DATE_TIME_COMMIT` is defined nowhere (m22's `ui/contract/component/🦀️.rs`, not staged); the new `BlockListPreview.option_count` needs the forms stage",
"renderer":"**FAILS alone**: `CapturedWindowConfigPackEntry` is defined only by the plugin stage",
"plugin":"**FAILS**: `captured_window_config_packs`, `replay_ingress_scope`, `unsupported_fault` are defined nowhere (their definitions are in m22 files that are not staged); the new crate `📚️references` is not a member of the root `Cargo.toml`",
"forms":"**FAILS**: needs the ui, plugin and playbook stages (`option_count`, `action_writes`, the feedback fields), of which ui and plugin fail; uses `UI_UTC_DATE_TIME_COMMIT`"}
n=collections.Counter(r["class"] for r in C.values());saved_n=collections.Counter(v["state"] for v in saved.values())
o=[f"# 🛰️ g1-m22: unsent work over live, {time.strftime('%d December %H:%M')}","",
"Built by `m22-now.py`, `-check.ts`, `-saved.py`, `-merged.py`, `-undone.py`, `-rust.py`, `-report.py`. Nothing was landed, nothing on g1-m22 was changed. The old `m22-work-*-stage` folders are untouched and **should not be landed**. The decisions for the user are in `for-the-user-m22-2026-12-30.md`.","",
"## Result","",f"- Files of the old stages: {len(C)-5} in the 20 areas and 5 more in the CHECK stage. In the new stages: {sum(s['n'] for s in S)} files in {len(S)} stages.",
f"- Not staged: {len(UNDONE)} for which m22 holds the shared text now (`~/.local/share/semio/m22-now-UNDONE-THERE`), {n['c']} conflict or newer on m22, {len(held)} held by the name check, {n['d']} already on live, {n['deleted']} deleted before.",
"- TypeScript name check (forward and reverse), per stage and over all together: 0 findings in what is staged.",
"- **It does not cover Rust. By reading, most of the large Rust stages do not compile** (column Rust). Landing order alone does not cure it: ui and plugin use names that no stage and no live file defines.",
f"- Bases against live when this report was written: {sum(len(s['moved']) for s in S)} moved.","",
"## Surprises","",f"- {sum(v!='its time is not that of an arrival: maybe edited on m22' for v in merged.values())} files that are newer on m22 carry the time of an arriving publication (inferred: m22's receiver joins what arrives into its unsent text); {sum(v=='ok' for v in merged.values())} of them are in `m22-now-merged-stage`. For three no arrival explains the time: somebody may be working on g1-m22.",
"- `m22-work-packs-stage` would break a TypeScript import of live's `🎞️frame-codec/🟦️.ts`; three files are held (below).",
"- Many of the files that m22 no longer holds were replaced by the program on 29 December 02:30, not by their author (`g1-m22-replaced-2026-12-29.md`).","",
"## Stages","","Numbers are those of the report of 18:59. `pixels` (7) is empty now: both of its files are among those m22 no longer holds; the folder moved to `m22-now-UNDONE-THERE/emptied-pixels`. Promote check: `would-promote.py`, run for stages 1 to 13 only; it looks only at files the tools' promotion reaches.","",
"| # | Stage (`~/.local/share/semio/`) | Files | New | Edit | Name check (TS) | Rust, by reading | Promote exit |","|---|---|---|---|---|---|---|---|"]
for s in S:
    a=s["name"][8:-6];o.append(f"| {nr(s)} | `{s['name']}` | {s['n']} | {s['new']} | {s['edit']} | {'clean' if not s['moved'] else 'BASE MOVED '+str(len(s['moved']))} | {RUST.get(a,'no Rust')} | {PROMOTE.get(a,'not run')} |")
o+=["","\"Close by\" = a held, conflicting, doubtful or baseless m22 file in the same folder or two below: the stage may then be only part of that author's change. A name check cannot see that.","",
"## Tests for g1-m16","","Not run. TS = test-named sources in the stage or live ones that import a stage file. Crates are inferred from the folder layout of stage files and of live files that name them; run their tests and at least a check.",""]
for s in S:
    o+=[f"### {nr(s)}. {s['name']}",""]
    o+=[f"- `{p}`"+("" if p in s["b"] else " (live)") for p in s["ts"]] or ["- TS test files: none found"]
    o+=["- Crates: "+(", ".join(f"`{c}`" for c in s["crates"]) or "none"),""]
    rsT=sorted(p for p in s["b"] if p.endswith(".rs") and TEST.search(p))
    if rsT:o+=["Rust test sources in the stage:",""]+[f"- `{p}`" for p in rsT]+[""]
    if s["near"]:o+=["Close by, not in the stage:",""]+[f"- `{p}` ({C[p]['why'] if p in C and 'why' in C[p] else held.get(p) and 'name check' or srt.get(p,{}).get('state')})" for p in s["near"]]+[""]
o+=["## (c) conflict or older: not staged","","\"m22 only\" = lines of the stage text that live lacks; \"live only\" = lines of live that the stage text (or the join) would remove.","",
"| Stage sha | m22 now | Live | m22 text of | m22 now of | Live sent | m22 only | live only | Why | File |","|---|---|---|---|---|---|---|---|---|---|"]
for p,r in C.items():
    if r["class"]=="c":
        last=r.get("last");o.append(f"| {h8(r['stage'])} | {h8(saved[p]['now'])} | {h8(r['live'])} | {when(r.get('m22-time'))} | {when(saved[p]['mtime'])} | {when(last[0])+' '+last[1] if last else when(r.get('live-time'))} | {r.get('m22-lines-not-on-live')} | {r.get('live-lines-dropped')} | {r['why']} | `{p}` |")
o+=["","Why the merged stage did not take them:",""]+[f"- `{p}`: {v}" for p,v in merged.items() if v!="ok"]
o+=["","## Held by the name check","","| Stage sha | Live | File | Why |","|---|---|---|---|"]+[f"| {h8(C[p]['stage'])} | {h8(C[p]['live'])} | `{p}` | {w} |" for p,w in held.items()]
o+=["","## (d) already on live",""]+[f"- `{p}`" for p,r in C.items() if r["class"]=="d"]
o+=["","## Deleted before","",*([f"- `{p}`: {r['why']}" for p,r in C.items() if r["class"]=="deleted"] or ["None: no new file of the stages has a delete in any journal or in the git history."])]
o+=["","## Saved copy against m22 (measured)","",f"`slow-copy.py m22 900 2` ran (381 files looked at, 120 new texts, none named but missing), then all {len(saved)} paths of the 20 stages were read from m22: {saved_n['same']} equal to the saved text, {saved_n['differs']} differ, {saved_n['took-live']} hold the shared text now. 2 more equal the saved copy of today but not the text the stage was made of. The root `Cargo.toml` was read separately (`slow-copy.py` does not visit the root folder). The 5 CHECK files were read once: `clip-planes` holds the shared text, 4 are unchanged, new, never deleted, and staged.",
"","## Set aside in `m22-now-UNDONE-THERE`",""]+[f"- `{p}` (from `{v['stage']}`): {v['why']}" for p,v in UNDONE.items()]
o+=["","## Not checked","","- No type check, compiler or test.","- Rust was judged by reading diffs with a name search: changed signatures, traits, visibility and borrow rules were not checked. FAILS names one reason found; there may be more.","- TypeScript check: `mod` paths without `#[path]`, names inside imported JSON, files read by path at run time, and features beyond what the check reads.",
"- Whether a joined file is right in meaning (a clean join can hold the same addition twice).",f"- m22 work outside the 20 stages: not re-sorted. The 06:29 sort left out {len(left)} paths as conflict, doubtful or without base, and 48 files as possibly in the middle of work; files m22 wrote since then were copied, not sorted.",
"- Live and m22 both move; bases are true for the minute of this report only.",""]
open(HERE+"m22-now-2026-12-30.md","w",encoding="utf8").write("\n".join(o))
print(n,len(S),[(s["name"][8:-6],s["n"],s["new"],s["edit"],s["prod"],s["rs"],len(s["near"]),len(s["moved"]),len(s["ts"]),len(s["crates"])) for s in S])
