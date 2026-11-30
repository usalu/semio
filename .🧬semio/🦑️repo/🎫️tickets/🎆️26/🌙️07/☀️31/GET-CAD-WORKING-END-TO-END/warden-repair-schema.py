"""Edits the host warden schema text for the memory repair (one-off, kept as the record of the change)."""
import glob
import json
import re

HOST = glob.glob("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")[0]
PATH = HOST + "/🛡️warden/🧬️schema/🔣️.json"
text = open(PATH, encoding="utf-8").read()


def sub(old, new, count=1):
    global text
    assert text.count(old) >= 1, old[:80]
    if count == 1:
        assert text.count(old) == 1, (text.count(old), old[:80])
    text = text.replace(old, new)


sub('        "swapRoomMaximumBasisPoints": 5000,\n', '''        "swapRoomMaximumBasisPoints": 600,
        "swapRoomMaximumMegabytes": 1024,
        "swapGrowthGuardMegabytesPerMinute": 256,
        "swapGrowthWindowSeconds": 60,
        "victimMinimumMegabytes": 64,
        "suspendFootprintMaximumMegabytes": 1024,
        "unadmittedClaimSeconds": 20,
        "unadmittedNeedMinimumMegabytes": 256,
        "respawnHoldMaximumSeconds": 120,
        "respawnPollMilliseconds": 1000,
''')

en_add = (" Memory repair of 2026-11-29 (the macOS out-of-application-memory panel showed from 15:21 to 18:10 although the warden ran): "
          "(1) the OS pressure critical is always severe danger and ends consumers (it never only suspends): the victims go by the memory their end really frees (the footprint the kernel charges, compressed memory included, of the whole tree, linkers below a compiler included), largest first, and a process whose end or suspension frees less than victimMinimumMegabytes is never a victim (the recorded alarms show 240 of 279 actions between 15:14 and 15:24 on subjects of 0 to 1 MB, one slice worker suspended 230 times); the deficit is at least pressureDeficitMegabytes. "
          "(2) Suspension is used at guard only, and only for a subject whose footprint is at most suspendFootprintMaximumMegabytes: a stopped process keeps its compressed memory, so stopping a large one frees nothing; a subject suspended flapMaximumSuspensions times within flapWindowSeconds is never suspended again, at any level. "
          "(3) Swap is not headroom on macOS: the swap room is bounded by swapRoomMaximumBasisPoints (600, 983 MB on 16 GB) and swapRoomMaximumMegabytes (1024) because the recorded alarms read a headroom of 9,870 to 10,892 MB (the old room of 8,192 MB, half of the physical memory) with 1,678 to 2,700 MB available while the kernel reported critical and swap grew to 8 GB; with the bounded room the same samples read 2,700 to 3,700 MB, below the headroom guard line. A swap that grows by swapGrowthGuardMegabytesPerMinute (256) over swapGrowthWindowSeconds (60) with the available memory below the resume line is guard (the recorded swap grew from about 0 to 8 GB in 70 minutes, 117 MB per minute on average and several hundred in the bursts), so the warden holds early. "
          "(4) A heavy process tree (a kind with `admission`) that has no ancestor holding a grant of the capacity gate is unadmitted: for unadmittedClaimSeconds the warden tries to book a grant for it at the same queue (the gate of `repo capacity run`, priority lent, reservation of its kind or its footprint, at least unadmittedNeedMinimumMegabytes); a tree the host cannot carry (refused after the claim time, or at danger) is ended with SIGTERM, newest first, with a message that names `repo capacity run`. "
          "(5) A restart of a slice worker or a stage waits while the warden holds, at most respawnHoldMaximumSeconds, polled every respawnPollMilliseconds.")
de_add = (" Speicher-Reparatur vom 29.11.2026 (das macOS-Fenster für zu wenig Anwendungsspeicher erschien von 15:21 bis 18:10, obwohl der Wächter lief): "
          "(1) Kritischer Betriebssystemdruck ist immer schwere Gefahr und beendet Verbraucher (er hält nie nur an): die Opfer gehen nach dem Speicher, den ihr Ende wirklich freigibt (der vom Kernel berechnete Footprint inklusive komprimiertem Speicher, des ganzen Baums inklusive Linker unter einem Compiler), größte zuerst, und ein Prozess, dessen Ende oder Anhalten weniger als victimMinimumMegabytes freigibt, ist nie ein Opfer (die aufgezeichneten Alarme zeigen 240 von 279 Aktionen zwischen 15:14 und 15:24 auf Subjekten mit 0 bis 1 MB, ein Slice-Worker wurde 230 Mal angehalten); das Defizit beträgt mindestens pressureDeficitMegabytes. "
          "(2) Anhalten gilt nur in der Wache und nur für ein Subjekt, dessen Footprint höchstens suspendFootprintMaximumMegabytes beträgt: ein angehaltener Prozess behält seinen komprimierten Speicher, ein großer freigibt also nichts; ein Subjekt, das flapMaximumSuspensions Mal innerhalb von flapWindowSeconds angehalten wurde, wird auf keiner Stufe erneut angehalten. "
          "(3) Swap ist auf macOS keine Reserve: der Swap-Spielraum ist durch swapRoomMaximumBasisPoints (600, 983 MB bei 16 GB) und swapRoomMaximumMegabytes (1024) begrenzt, weil die aufgezeichneten Alarme eine Reserve von 9.870 bis 10.892 MB (der alte Spielraum von 8.192 MB, die Hälfte des physischen Speichers) bei 1.678 bis 2.700 MB verfügbar lasen, während der Kernel kritisch meldete und der Swap auf 8 GB wuchs; mit dem begrenzten Spielraum lesen dieselben Proben 2.700 bis 3.700 MB, unter der Wachlinie der Reserve. Ein Swap, der innerhalb von swapGrowthWindowSeconds (60) um swapGrowthGuardMegabytesPerMinute (256) wächst, mit dem verfügbaren Speicher unter der Wiederaufnahmelinie, ist Wache (der aufgezeichnete Swap wuchs in 70 Minuten von etwa 0 auf 8 GB, im Mittel 117 MB je Minute und in den Stößen mehrere hundert), der Wächter hält also früh an. "
          "(4) Ein schwerer Prozessbaum (eine Art mit `admission`) ohne Vorfahren, der eine Zusage des Kapazitätstors hält, ist unzugelassen: der Wächter versucht unadmittedClaimSeconds lang, ihm an derselben Warteschlange eine Zusage zu buchen (das Tor von `repo capacity run`, Priorität lent, Reservierung seiner Art oder seines Footprints, mindestens unadmittedNeedMinimumMegabytes); einen Baum, den der Host nicht tragen kann (nach der Anspruchszeit abgelehnt oder bei Gefahr), beendet er mit SIGTERM, den neuesten zuerst, mit einer Meldung, die `repo capacity run` nennt. "
          "(5) Ein Neustart eines Slice-Workers oder einer Stufe wartet, solange der Wächter hält, höchstens respawnHoldMaximumSeconds, abgefragt alle respawnPollMilliseconds.")
text_lines = text.split("\n")
assert text_lines[6].lstrip().startswith('"description"') and text_lines[7].lstrip().startswith('"descriptionDe"')
assert text_lines[6].endswith('",') and text_lines[7].endswith('",')
text_lines[6] = text_lines[6][:-2] + en_add + '",'
text_lines[7] = text_lines[7][:-2] + de_add + '",'
text = "\n".join(text_lines)

kinds_start = text.index('    "Kinds": {')
kinds_end = text.index('    "Roots": {')
kinds_block = text[kinds_start:kinds_end]
SRC_CARGO = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts"
SRC_UNIT = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts"
SRC_EXEC = "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts"
SRC_TSC = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts"
SRC_STORY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️storybook/📜️script.ts"


def kind(name, rank, pattern, actions, signal, cap=None, bp=None, critical=False, admission=None, standalone=False, source=SRC_EXEC, extra=""):
    parts = [f'"name": "{name}"', f'"rank": {rank}', '"pattern": "' + pattern.replace("\\", "\\\\") + '"', '"actions": [' + ", ".join(f'"{a}"' for a in actions) + ']', f'"signal": "{signal}"', '"scope": "tree"']
    if cap is not None:
        parts.append(f'"capMegabytes": {cap}')
    if bp is not None:
        parts.append(f'"capBasisPoints": {bp}')
    if critical:
        parts.append('"capCritical": true')
    if admission is not None:
        parts.append(f'"admission": {admission}')
    if standalone:
        parts.append('"standalone": true')
    parts.append(f'"source": "{source}"')
    return "        {" + ", ".join(parts) + "}"


kinds = [
    ("remote-unit", dict(bp=5000)),
    ("local-unit", dict(bp=5000)),
    ("linker", dict(rank=22, pattern=r"^(?:\S*/)?(?:ld|ld64|ld\.lld|ld64\.lld|lld|rust-lld|wasm-ld|wasm-component-ld|mold|rust-objcopy|llvm-objcopy|link)(?:\.exe)?(?:\s|$)", actions=["suspend", "cancel"], signal="SIGKILL", cap=8192, bp=3500, standalone=True, source=SRC_UNIT)),
    ("pool-child", dict(bp=3000)),
    ("farm-worker", dict(bp=2000)),
    ("warm-deriver", dict(bp=3000)),
    ("heavy-question", dict(bp=3500)),
    ("browser", dict(bp=2200, admission=1536)),
    ("headless-browser", dict(bp=2200, admission=1536)),
    ("vite", dict(rank=47, pattern=r"^(?:\S*/)?(?:bun|node)(?:\.exe)?\s.*(?:/vite/bin/vite\.js|/\.bin/vite|/storybook/(?:bin|dist)/|/@storybook/[^\s]*/(?:bin|dist)/)", actions=["suspend", "cancel"], signal="SIGKILL", cap=4096, bp=2000, admission=1024, source=SRC_STORY)),
    ("tsc", dict(rank=48, pattern=r"^(?:\S*/)?(?:bun|node)(?:\.exe)?\s.*(?:/typescript/(?:lib|bin)/tsc(?:\.js)?|/\.bin/tsc|/tsgo)(?:\s|$)", actions=["suspend", "cancel"], signal="SIGKILL", cap=6144, bp=2500, admission=2048, source=SRC_TSC)),
    ("wasm-tool", dict(rank=49, pattern=r"^(?:\S*/)?(?:wasm-opt|wasm-bindgen|wasm-tools|wasm-pack|wit-bindgen|wasm-strip|wasm2wat|wasm-merge|wasm-metadce|wasm-snip|wizer|twiggy)(?:\.exe)?(?:\s|$)", actions=["suspend", "cancel"], signal="SIGKILL", cap=6144, bp=3000, admission=1024, source=SRC_CARGO)),
    ("test", dict(bp=4000, admission=1024)),
    ("vitest", dict(rank=51, pattern=r"^(?:\S*/)?(?:bun|node)(?:\.exe)?\s.*(?:/vitest/vitest\.mjs|/vitest/dist/cli|/\.bin/vitest)(?:\s|$)", actions=["suspend", "cancel"], signal="SIGKILL", cap=8192, bp=3000, admission=2048)),
    ("vitest-worker", dict(bp=3000)),
    ("bun-eval", dict(rank=53, pattern=r"^(?:\S*/)?bun(?:\.exe)?\s+(?:-[-\w=./]+\s+)*(?:--eval|-e|--print)(?:\s|=)", actions=["suspend", "cancel"], signal="SIGKILL", cap=3072, bp=1500, admission=512)),
    ("test-binary", dict(pattern=r"^(?:/|[A-Za-z]:[\\/])\S*[\\/]deps[\\/][^/\\\s]+-[0-9a-f]{16}(?:\.exe)?(?:\s|$)", bp=4000, admission=1024)),
]

lines = [l for l in kinds_block.split("\n")]
out = []
existing = {}
for line in lines:
    m = re.match(r'        \{"name": "([^"]+)", "rank": (\d+)', line)
    if m:
        existing[m.group(1)] = line.rstrip(",")
for name, row in kinds:
    if name in existing:
        line = existing[name]
        if "pattern" in row:
            line = re.sub(r'"pattern": "(?:[^"\\]|\\.)*"', lambda _m: '"pattern": "' + row["pattern"].replace("\\", "\\\\") + '"', line, count=1)
        if "bp" in row:
            line = line.replace('"scope": "tree"', '"scope": "tree", "capBasisPoints": %d' % row["bp"], 1) if "capBasisPoints" not in line else line
            line = re.sub(r'("capBasisPoints": )\d+', r"\g<1>%d" % row["bp"], line)
        if row.get("admission") is not None:
            line = line.replace(', "source":', f', "admission": {row["admission"]}, "source":', 1)
        existing[name] = line
    else:
        existing[name] = kind(name, row["rank"], row["pattern"], row["actions"], row["signal"], row.get("cap"), row.get("bp"), row.get("critical", False), row.get("admission"), row.get("standalone", False), row.get("source", SRC_EXEC))
order = ["remote-unit", "local-unit", "linker", "pool-child", "farm-worker", "warm-deriver", "heavy-question", "browser", "headless-browser", "vite", "tsc", "wasm-tool", "test", "vitest", "vitest-worker", "bun-eval", "test-binary", "foreign-git-read", "slice-worker", "cargo", "stage"]
existing["slice-worker"] = existing["slice-worker"].replace('"scope": "tree", "capMegabytes": 6144', '"scope": "tree", "capMegabytes": 6144, "capBasisPoints": 2500', 1)
existing["cargo"] = existing["cargo"].replace(', "source":', ', "admission": 1536, "source":', 1)
head_end = kinds_block.index('      "const": [\n') + len('      "const": [\n')
tail_start = kinds_block.index("\n      ]\n    },")
head = kinds_block[:head_end]
head = head.replace(' A kind with `ceiling: \\"unit\\"` runs compile units', ' capBasisPoints bounds the cap of the kind to a share of the physical memory (the effective cap is the least of capMegabytes, capBasisPoints and Policy.capMaximumBasisPoints), so a 6 GB cap never stands for a worker on a 16 GB host. A kind with `admission` (megabytes) is the root of a heavy tree: without a grant of the capacity gate among its ancestors it is unadmitted (see Policy). A kind with `standalone: true` is a subject only when no subject is among its ancestors (its memory belongs to the compiler or tool that started it otherwise). A kind with `ceiling: \\"unit\\"` runs compile units', 1)
assert "capBasisPoints bounds" in head
text = text[:kinds_start] + head + ",\n".join(existing[n] for n in order) + kinds_block[tail_start:] + text[kinds_end:]

ident_start = text.index('    "Identities": {')
const_at = text.index('      "const": [\n', ident_start)
const_end = text.index("\n      ]", const_at)
body = text[const_at + len('      "const": [\n'):const_end]
items = json.loads("[" + body + "]")
items = [i for i in items if not i.endswith("\\s.*<workspace>/")]
extra = [
    r"^(?:/|[A-Za-z]:[\\/])\S*[\\/]deps[\\/][^/\\\s]+-[0-9a-f]{16}(?:\.exe)?(?:\s|$)",
    r"^(?:\S*/)?(?:ld|ld64|ld\.lld|ld64\.lld|lld|rust-lld|wasm-ld|wasm-component-ld|mold|rust-objcopy|llvm-objcopy)(?:\.exe)?(?:\s|$)",
    r"^(?:\S*/)?(?:wasm-opt|wasm-bindgen|wasm-tools|wasm-pack|wit-bindgen|wasm-strip|wasm2wat|wasm-merge|wasm-metadce|wasm-snip|wizer|twiggy)(?:\.exe)?(?:\s|$)",
    r"^(?:\S*/)?(?:bun|node)(?:\.exe)?\s.*(?:/typescript/(?:lib|bin)/tsc(?:\.js)?|/\.bin/tsc|/tsgo|/vite/bin/vite\.js|/\.bin/vite|/vitest/vitest\.mjs|/vitest/dist/cli|/\.bin/vitest|/storybook/(?:bin|dist)/)",
    r"^(?:\S*/)?bun(?:\.exe)?\s+(?:-[-\w=./]+\s+)*(?:--eval|-e|--print)(?:\s|=)",
    r"^(?:\S*/)?(?:cargo|rustc|rustdoc|clippy-driver)(?:\.exe)?(?:\s|$)",
]
items = items + extra
text = text[:const_at + len('      "const": [\n')] + ",\n".join("        " + json.dumps(i, ensure_ascii=False) for i in items) + text[const_end:]

sub('"swap-free", "grant"]}', '"swap-free", "grant", "swap-growth"]}')
sub('"reason": {"enum": ["guard", "danger", "overdue", "limit", "calm", "cap", "ceiling"]}', '"reason": {"enum": ["guard", "danger", "overdue", "limit", "calm", "cap", "ceiling", "unadmitted"]}', count=2)
text = text.replace('"enum": ["guard", "danger", "overdue", "limit", "calm", "cap", "ceiling"]', '"enum": ["guard", "danger", "overdue", "limit", "calm", "cap", "ceiling", "unadmitted"]')

sub('''        "swapVolumeFreeMegabytes": {"type": ["integer", "null"], "minimum": 0},
''', '''        "swapVolumeFreeMegabytes": {"type": ["integer", "null"], "minimum": 0},
        "swapGrowthMegabytesPerMinute": {"type": ["number", "null"], "minimum": 0, "description": "How fast the swap in use grew over the last swapGrowthWindowSeconds (megabytes per minute, never negative); null or absent while the window is not yet covered. At or above swapGrowthGuardMegabytesPerMinute with the available memory below the resume line the level is guard (trigger swap-growth)."},
''')

sub('''        "held": {"type": "boolean",''', '''        "capBasisPoints": {"type": "integer", "minimum": 1, "maximum": 10000, "description": "The share of the physical memory the kind may hold at most, bounding capMegabytes on a small host."},
        "admission": {"type": "integer", "minimum": 1, "description": "The megabytes a heavy tree of this kind asks for at the capacity gate when it runs without a grant (the root of the tree; see Policy unadmitted)."},
        "unadmitted": {"enum": ["claiming", "refused"], "description": "Set by the loop for the root of a heavy tree without a grant among its ancestors: claiming while the warden tries to book a grant for it at the capacity gate, refused when the gate said no for unadmittedClaimSeconds. A refused tree is ended at any level, a claiming one only at danger, newest first, with signal SIGTERM."},
        "held": {"type": "boolean",''')

en = {
 "swap-growth_guard": "the swap in use is growing fast and available memory is below the resume line",
 "unadmitted": "it runs without a capacity grant and the host cannot carry it: start heavy commands as `repo capacity run -- <command>` (or through `repo`), or wait until the host memory is calm",
}
de = {
 "swap-growth_guard": "der belegte Swap wächst schnell und der verfügbare Speicher liegt unter der Wiederaufnahmelinie",
 "unadmitted": "er läuft ohne Kapazitätszusage und der Host kann ihn nicht tragen: schwere Befehle als `repo capacity run -- <Befehl>` (oder über `repo`) starten oder warten, bis der Host-Speicher ruhig ist",
}
sub('"grant": "a process runs well above the memory its grant reserved while the host has no spare memory"', '"grant": "a process runs well above the memory its grant reserved while the host has no spare memory", "swap-growth": "%s"' % en["swap-growth_guard"])
sub('"grant": "ein Prozess liegt weit über dem Speicher, den seine Zusage reserviert hat, während der Host keinen freien Speicher mehr hat"', '"grant": "ein Prozess liegt weit über dem Speicher, den seine Zusage reserviert hat, während der Host keinen freien Speicher mehr hat", "swap-growth": "%s"' % de["swap-growth_guard"])
sub('"danger": "the host was critically short of memory"', '"danger": "the host was critically short of memory", "unadmitted": "%s"' % en["unadmitted"])
sub('"danger": "der Host hatte kritisch wenig Speicher"', '"danger": "der Host hatte kritisch wenig Speicher", "unadmitted": "%s"' % de["unadmitted"])
sub('"pressure": "memory pressure is critical",', '"pressure": "memory pressure is critical: consumers are ended by the memory their end frees, never only suspended",')
sub('"pressure": "der Speicherdruck ist kritisch",', '"pressure": "der Speicherdruck ist kritisch: Verbraucher werden nach dem Speicher beendet, den ihr Ende freigibt, nie nur angehalten",')
open(PATH, "w", encoding="utf-8").write(text)
print("ok")
