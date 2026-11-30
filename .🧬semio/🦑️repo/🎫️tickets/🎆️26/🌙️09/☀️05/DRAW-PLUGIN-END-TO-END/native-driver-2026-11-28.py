#!/usr/bin/env python3
"""🚦️ Serial native test driver for the Draw ticket: one capacity request at a time, retrying only refusals and SIGTERM, never compile errors or failed tests; appends one section per step to draw-native-tests-2026-11-28.md."""
import glob, os, re, subprocess, sys, time
os.environ.pop("SEMIO_SOURCE_SNAPSHOT_MODE", None)
T = os.path.dirname(os.path.abspath(__file__))
G = os.path.join(T, "🗑️generated")
REPORT = os.path.join(T, "draw-native-tests-2026-11-28.md")
RUN = os.path.join(T, "native-green-run-2026-11-28.sh")
PKG = "semio-s-artifact-draw-drawing"
DRAW = os.path.join(T, "../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml")

def members():
    import re as r
    s = open(os.path.normpath(DRAW)).read()
    base = os.path.dirname(os.path.normpath(DRAW))
    out = []
    for m in r.findall(r'"([^"]+)"', r.search(r'members\s*=\s*\[(.*?)\]', s, r.S).group(1)):
        out.append(r.search(r'^name\s*=\s*"([^"]+)"', open(os.path.join(base, m, "Cargo.toml")).read(), r.M).group(1))
    return out

def log_text(label):
    text = ""
    for f in sorted(glob.glob(os.path.join(G, f"g28-{label}-a*.txt"))):
        text += open(f, errors="replace").read()
    return text

def classify(text):
    results = re.findall(r"^test result: (\w+)\. (\d+) passed; (\d+) failed", text, re.M)
    compile_error = re.search(r"^error\[E\d+\]|could not compile", text, re.M)
    return results, compile_error

def run_step(label, args, ws=None, extra_env=None):
    for r in range(1, 61):
        lab = f"{label}-r{r}"
        env = dict(os.environ)
        if ws: env["WS"] = ws
        if extra_env: env.update(extra_env)
        subprocess.run(["sh", RUN, lab] + args, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        text = log_text(lab)
        results, compile_error = classify(text)
        if results or compile_error:
            return lab, text, results, compile_error
        time.sleep(300)
    return lab, text, [], None


def unit_stats(text):
    import collections
    kinds = collections.Counter(re.findall(r"unit:[a-z][a-z-]*", text))
    out = ["", "Unit cache: " + (", ".join(f"`{k}` x{v}" for k, v in sorted(kinds.items())) if kinds else "no `unit:*` lines in the log")]
    for l in re.findall(r"^\[repo cargo\] units: .*$", text, re.M)[-1:]:
        out.append("Summary: `" + l[:300] + "`")
    refused = [l[:300] for l in text.splitlines() if "host store refused" in l]
    out.append(f"Host store refused: {len(refused)}" + ("".join(f"\n- `{l}`" for l in refused[:5])))
    return out

def verbatim(text):
    seen = []
    for l in text.splitlines():
        if re.search(r"\[returned-pump\]|\[TRACE\] Drawing live|\[DEBUG\] a2 outcome", l) and l not in seen:
            seen.append(l)
    return ["", "Verbatim diagnostics:"] + [f"- `{l[:700]}`" for l in seen[:30]] if seen else ["", "Verbatim diagnostics: none printed"]


def law_blocks(text):
    blocks, cur, name = {}, [], None
    for l in text.splitlines():
        m = re.match(r"^test (\S+) \.\.\.(.*)$", l)
        if m:
            if name is not None: blocks[name] = cur
            name, cur = m.group(1), []
            if m.group(2).strip() in ("ok", "FAILED"): blocks[name] = cur; name = None
            continue
        if re.match(r"^(ok|FAILED)$", l.strip()) and name is not None:
            blocks[name] = cur; name = None; continue
        if name is not None: cur.append(l)
    if name is not None: blocks[name] = cur
    return blocks

def pump_report(text, laws):
    out = ["", "Pump lines per law (first 8 and last, verbatim):"]
    blocks = law_blocks(text)
    for law in laws:
        names = [n for n in blocks if law in n]
        lines = []
        for n in names: lines += [l for l in blocks[n] if "[returned-pump" in l]
        if not lines:
            fail = re.search(r"---- \S*" + re.escape(law) + r"\S* stdout ----\n(.*?)(?=\n---- |\nfailures:)", text, re.S)
            if fail: lines = [l for l in fail.group(1).splitlines() if "[returned-pump" in l]
        out.append(f"- `{law}`: {len(lines)} pump lines")
        for l in lines[:8]: out.append(f"  - `{l[:600]}`")
        if len(lines) > 8: out.append(f"  - last: `{lines[-1][:600]}`")
    return out

def rebuild_evidence(logs):
    root = os.path.normpath(os.path.join(T, "../../../../../../../✏️s/🔌️plugins/🖍️draw"))
    out = ["", "Rebuild evidence:"]
    files = subprocess.run(["grep", "-rl", "--include=*.rs", "returned-pump", root], capture_output=True, text=True).stdout.split()
    for f in files:
        out.append(f"- source `{os.path.relpath(f, root)[-120:]}` mtime {time.strftime('%F %T', time.localtime(os.stat(f).st_mtime))}")
    for lg in logs:
        st = os.stat(lg)
        born = getattr(st, "st_birthtime", st.st_ctime)
        txt = open(lg, errors="replace").read()
        comp = sorted(set(re.findall(r"Compiling (semio-s-artifact-draw-drawing-[a-z0-9-]*)", txt)))
        out.append(f"- log `{os.path.relpath(lg, T)}` started {time.strftime('%F %T', time.localtime(born))}, finished {time.strftime('%F %T', time.localtime(st.st_mtime))}; compiled draw crates: {', '.join(comp) or 'none'}")
    return out

def snapshot_lines(text):
    found = []
    for l in text.splitlines():
        if re.search(r"snapshot", l, re.I) and "unit" not in l.lower()[:10] and l not in found and not l.startswith(("warning", " ", "[capacity]")):
            found.append(l)
    return ["", f"Source snapshot mode OFF (live tree; mode on fails with unknown command cargo), step finished {time.strftime('%F %H:%M')}:"] + ([f"- `{l[:400]}`" for l in found[:6]] if found else ["- no snapshot line printed in the log"])


def coverage(title, label, filters):
    subprocess.run([sys.executable, os.path.join(T, "native-coverage-2026-11-28.py"), title, label] + filters)


def work_close_report(text):
    lines = [l for l in text.splitlines() if "[work-close]" in l]
    out = ["", f"`[work-close]` lines: {len(lines)} printed (first 6 = iterations 0-5, then the last 9, verbatim):"]
    if not lines: return out + ["- none printed"]
    for l in lines[:6]: out.append(f"- `{l[:700]}`")
    if len(lines) > 15: out.append(f"- ... {len(lines) - 15} lines omitted ...")
    for l in lines[max(6, len(lines) - 9):]: out.append(f"- `{l[:700]}`")
    return out

def report(step, labs):
    rows = []
    lines = [f"\n## {step} ({time.strftime('%Y-%m-%d %H:%M')})\n", "| crate | passed | failed | verdict | log |", "| --- | --- | --- | --- | --- |"]
    details = []
    for crate, lab, text, results, ce in labs:
        passed = sum(int(p) for _, p, _ in results)
        failed = sum(int(f) for _, _, f in results)
        green = bool(results) and failed == 0 and passed > 0 and all(o == "ok" for o, _, _ in results)
        verdict = "green" if green else ("compile error" if ce and not results else ("no tests" if results and failed == 0 and passed == 0 else ("FAILED" if failed else "no result")))
        logs = ", ".join(os.path.relpath(f, T) for f in sorted(glob.glob(os.path.join(G, f"g28-{lab}-a*.txt")))[-1:])
        lines.append(f"| {crate} | {passed} | {failed} | {verdict} | `{logs}` |")
        for name in re.findall(r"^test (\S+) \.\.\. FAILED", text, re.M):
            m = re.search(r"---- " + re.escape(name) + r" stdout ----\n(.*?)(?=\n---- |\nfailures:)", text, re.S)
            panic = ""
            if m:
                pm = re.search(r"^thread .* panicked at .*\n(.*)$|^(.*panicked at.*)$", m.group(1), re.M)
                panic = (pm.group(0) if pm else m.group(1).strip().splitlines()[-1] if m.group(1).strip() else "")[:600]
            details.append(f"- `{crate}` `{name}`: `{panic}`")
        for fault in set(re.findall(r"\[TRACE\] Drawing live envelope load faulted: .*", text)):
            details.append(f"- `{crate}` envelope fault: `{fault[:600]}`")
        if ce and not results:
            details.append(f"- `{crate}` compile: `{ce.group(0)[:200]}`")
    open(REPORT, "a").write("\n".join(lines + details + unit_stats("".join(t for _, _, t, _, _ in labs)) + snapshot_lines("".join(t for _, _, t, _, _ in labs))) + "\n")

def wait_label(label):
    while not any(f"PERSIST-DONE {label}" in l or f"PERSIST-GAVEUP {label}" in l for l in open(os.path.join(G, "g28.attempts"), errors="replace")):
        time.sleep(30)

if not os.path.exists(REPORT):
    open(REPORT, "w").write("# Draw native tests (2026-11-28)\n\nSteps run serially, one capacity request at a time; green means `test result: ok` with more than zero tests.\n")
if "--post-patch" in sys.argv:
    F1 = ["panels::", "window_laws", "envelope_laws", "command_laws", "delete_follows_the_armed_utility", "two_windows_with_different_armed_utilities_delete_different_things", "delete_selection_is_a_document_command_and_no_id_is_both_command_and_action", "original_export_read_returns_under_exact_physical_grants"]
    p1, t1, r1, c1 = run_step("pp1", ["test", "--no-fail-fast", "-p", PKG + "-editor-interaction-tests", "-p", PKG + "-editor-tests", "-p", PKG + "-editor-tests-2", "-p", PKG + "-editor-commands-tests", "--"] + F1 + ["--nocapture", "--test-threads=1"], extra_env={"A2_OUT": "1"})
    report("Step (pp1) after the patch batch: panel, window, envelope, delete, command and export-read laws", [("interaction-tests + editor-tests + editor-tests-2 + editor-commands-tests", p1, t1, r1, c1)])
    coverage("(pp1) post-patch laws", p1, F1)
    fault_lines = sorted(set(re.findall(r"\[TRACE\] Drawing live envelope load faulted: .*", t1)))
    open(REPORT, "a").write("\n".join(["", "Envelope refusal text (verbatim, distinct):"] + ([f"- `{l[:900]}`" for l in fault_lines] or ["- none printed"]) + work_close_report(t1) + ["", "`[returned-pump` lines in this request:"] + ([f"- `{l[:600]}`" for l in dict.fromkeys(l for l in t1.splitlines() if "[returned-pump" in l)][:12] or ["- none printed"])) + "\n")
    WL = ["drawing_owned_serializer_original_routes", "drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes", "drawing_compressed_png_original_funding", "original_export_blocked_font_reservation_returns_to_the_same_caller"]
    p2, t2, r2, c2 = run_step("pp2", ["test", "--no-fail-fast", "-p", PKG + "-write", "--"] + WL + ["--nocapture", "--test-threads=1"])
    report("Step (pp2) write crate laws after the patch batch", [(PKG + "-write", p2, t2, r2, c2)])
    coverage("(pp2) write laws", p2, WL)
    open(REPORT, "a").write("\n".join(pump_report(t2, WL[:3])) + "\n")
    for rnd_, ws_, crates_ in (("8", ".", "semio-plugin-ownership,semio-plugin-document-media,semio-plugin-instance-docs"), ("9", "🧰️framework", "semio-framework-job")):
        subprocess.run([sys.executable, os.path.join(T, "native-check-fw-2026-11-28.py"), rnd_, ws_, crates_])
    lab3, text3, results3, ce3 = run_step("a3w", ["test", "--no-fail-fast", "-p", "semio-plugin-ownership", "--", "eight_pending_worker_admissions_on_one_source", "a_second_pending_worker_is_admitted", "--nocapture"], ws=".")
    report("Step (a3) worker admission laws, semio-plugin-ownership (repo-root workspace)", [("semio-plugin-ownership", lab3, text3, results3, ce3)])
    coverage("(a3) worker admission laws", lab3, ["eight_pending_worker_admissions_on_one_source", "a_second_pending_worker_is_admitted"])
    stranded = [l for l in text3.splitlines() if re.search(r"stranded|STRANDED|phase", l)][:20]
    open(REPORT, "a").write("\n" + ("Verbatim stranded-phase lines:\n" + "\n".join(f"- `{l[:700]}`" for l in stranded) if stranded else "Verbatim stranded-phase lines: none printed") + "\n")
elif "--from-a2" in sys.argv or "--from-a4" in sys.argv:
    lab = "a2f-r0"
    if "--from-a2" in sys.argv:
        FILTERS = ["layers_panel_lists_default_layer", "catalogue_panel_lists_the_ten_draggable_layer_kinds_and_no_boolean_operation_rows", "drawing_labels_translate_panels_in_german", "export_document_downloads_png_dxf_and_dwg", "eight_concurrently_admitted", "original_export_read_returns_under_exact_physical_grants", "envelope_laws"]
        lab, text, results, ce = run_step("a2f", ["test", "--no-fail-fast", "-p", PKG + "-editor-tests", "-p", PKG + "-editor-tests-2", "--"] + FILTERS + ["--nocapture", "--test-threads=1"], extra_env={"A2_OUT": "1"})
        report("Step (a2) targeted laws, editor-tests + editor-tests-2", [("editor-tests + editor-tests-2", lab, text, results, ce)])
        coverage("(a2) targeted laws", lab, FILTERS)
        LAWS_A2 = ["original_export_read_returns_under_exact_physical_grants", "drawing_envelope_accepts_edits_without_assets", "drawing_live_envelope_submit_recursive", "drawing_live_initializer_candidate_container"]
        open(REPORT, "a").write("\n".join(verbatim(text) + pump_report(text, LAWS_A2)) + "\n")
    lawsum = lambda text: ["", "Per law:"] + [f"- `{n}`: {r}" for n, r in re.findall(r"^test (\S+) \.\.\. (ok|FAILED|ignored)$", text, re.M)]
    def failing(text):
        out = []
        for n in re.findall(r"^test (\S+) \.\.\. FAILED", text, re.M):
            m = re.search(r"---- " + re.escape(n) + r" stdout ----\n(.*?)(?=\n---- |\nfailures:)", text, re.S)
            body = m.group(1) if m else ""
            pm = re.search(r"panicked at [^\n]*\n(.*?)(?:\nnote:|\Z)", body, re.S)
            out.append(f"- `{n}`: `{(pm.group(1).strip() if pm else body.strip()[-400:])[:900]}`")
        return ["", "Failing assertions (verbatim):"] + out if out else []
    lab4a, text4a, results4a, ce4a = run_step("a4i", ["test", "--no-fail-fast", "-p", PKG + "-editor-interaction-tests"])
    report("Step (a4) panels: editor-interaction-tests (layers/properties panel laws)", [(PKG + "-editor-interaction-tests", lab4a, text4a, results4a, ce4a)])
    open(REPORT, "a").write("\n".join(lawsum(text4a) + failing(text4a)) + "\n")
    lab4b, text4b, results4b, ce4b = run_step("a4w", ["test", "--no-fail-fast", "-p", PKG + "-editor-tests", "--", "window_laws", "--test-threads=1"])
    report("Step (a4) window laws: editor-tests window_laws (rendered-tree gate runs inside render_registered_fixture_app)", [(PKG + "-editor-tests", lab4b, text4b, results4b, ce4b)])
    coverage("(a4) window laws", lab4b, ["window_laws"])
    open(REPORT, "a").write("\n".join(lawsum(text4b) + failing(text4b)) + "\n")
    labw, textw, resultsw, cew = run_step("a2w", ["test", "--no-fail-fast", "-p", PKG + "-write", "--", "drawing_owned_serializer_original_routes", "drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes", "drawing_compressed_png_original_funding", "--nocapture", "--test-threads=1"])
    report("Step (a2w) write crate pump laws", [(PKG + "-write", labw, textw, resultsw, cew)])
    coverage("(a2w) write crate pump laws", labw, ["drawing_owned_serializer_original_routes", "drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes", "drawing_compressed_png_original_funding"])
    LAWS_W = ["drawing_owned_serializer_original_routes", "drawing_owned_cad_text_and_json_routes_emit_independently_readable_bytes", "drawing_compressed_png_original_funding"]
    logs = sorted(glob.glob(os.path.join(G, f"g28-{lab}-a*.txt")))[-1:] + sorted(glob.glob(os.path.join(G, f"g28-{labw}-a*.txt")))[-1:]
    open(REPORT, "a").write("\n".join(pump_report(textw, LAWS_W) + rebuild_evidence(logs)) + "\n")
    lab3, text3, results3, ce3 = run_step("a3w", ["test", "--no-fail-fast", "-p", "semio-plugin-ownership", "--", "eight_pending_worker_admissions_on_one_source", "a_second_pending_worker_is_admitted", "--nocapture"], ws=".")
    report("Step (a3) worker admission laws, semio-plugin-ownership (repo-root workspace)", [("semio-plugin-ownership", lab3, text3, results3, ce3)])
    coverage("(a3) worker admission laws", lab3, ["eight_pending_worker_admissions_on_one_source", "a_second_pending_worker_is_admitted"])
    stranded = [l for l in text3.splitlines() if re.search(r"stranded|STRANDED|phase", l)][:20]
    open(REPORT, "a").write("\n" + ("Verbatim stranded-phase lines:\n" + "\n".join(f"- `{l[:700]}`" for l in stranded) if stranded else "Verbatim stranded-phase lines: none printed") + "\n")
elif "--fresh-a" in sys.argv:
    lab, text, results, ce = run_step("a5", ["test", "--no-fail-fast", "-p", PKG + "-editor-tests", "-p", PKG + "-editor-tests-2"])
    report("Step (a) rerun editor-tests + editor-tests-2", [("editor-tests + editor-tests-2", lab, text, results, ce)])
elif "--skip-a" not in sys.argv:
    wait_label("cmb6")
    rl = sorted(glob.glob(os.path.join(G, "g28-cmb6-r*-a1.txt")))
    labs = []
    for f in rl:
        lab = os.path.basename(f)[4:-7]
    lab = os.path.basename(rl[-1])[4:-7]
    text = log_text(lab)
    results, ce = classify(text)
    report("Step (a) editor-tests + editor-tests-2", [("editor-tests + editor-tests-2", lab, text, results, ce)])
members_all = members()
b = [PKG + "-write", PKG + "-editor-io-commands", PKG + "-editor"]
b = [c for c in b if c in members_all]
done = set(b) | {PKG + "-editor-tests", PKG + "-editor-tests-2"}
c = [m for m in members_all if m not in done]
for step, crates in (("Step (b) write, editor-io-commands, editor lib", b), ("Step (c) remaining drawing crates", c)):
    if ("--from-a2" in sys.argv or "--from-a4" in sys.argv or "--post-patch" in sys.argv) and step.startswith("Step (b)"): crates = [x for x in crates if not x.endswith("-write")]
    labs = []
    for crate in crates:
        lab, text, results, ce = run_step("d-" + crate.replace("semio-s-artifact-draw-drawing", "dd"), ["test", "--no-fail-fast", "-p", crate] + (["--lib"] if crate.endswith("-editor") else []))
        labs.append((crate, lab, text, results, ce))
    report(step, labs)
lab, text, results, ce = run_step("d-clock", ["test", "--no-fail-fast", "-p", "semio-framework-job", "clock"], ws="🧰️framework")
report("Step (d) semio-framework-job clock laws", [("semio-framework-job", lab, text, results, ce)])
open(os.path.join(G, "g28.attempts"), "a").write("DRIVER-DONE\n")
