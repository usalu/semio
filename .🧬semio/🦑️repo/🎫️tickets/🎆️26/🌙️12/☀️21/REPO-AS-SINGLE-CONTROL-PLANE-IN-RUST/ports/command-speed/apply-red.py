"""🚨️ Red-test rows 10 to 13. 10: three spawn-only rows were stale (their owners start the `repo` binary now), the retained worker partition only names the command runtime, and leases and doctor left the engine closure. 11: dead messages of the TypeScript commands that are Rust now, one missing message, consent part keys spelled out. 12: the activation test declares its process birth. 13: drift of loaded sources is information, so the law checks that the identity holds and that every edit is named. Exact hunks; nothing is written when one no longer fits. Usage: python3 apply-red.py [--check]"""
import os, sys

ROOT = os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
B = L + "🏗️build/"
E = L + "⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧮️engine-digest/"
HUNKS = []


def hunk(path, old, new):
    HUNKS.append((path, old, new))


hunk(E + '🔣️.json', '  {\n   "owner": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚀️launch/🟦️.ts",\n   "reference": "../../📜️script.ts",\n   "contract": {\n    "en": "The cache garbage collector starts the repo build script as a detached maintenance child. That child collects retired cache bytes and never runs an Nx task, so the script and everything only it reaches cannot change the bytes of a task.",\n    "de": "Der Cache-Sammler startet das Repo-Build-Skript als losgelösten Wartungs-Kindprozess. Dieses Kind sammelt stillgelegte Cache-Bytes ein und führt nie eine Nx-Task aus, daher können das Skript und alles, was nur es erreicht, die Bytes einer Task nicht ändern."\n   }\n  },\n', '  {\n   "owner": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/📸️retained/🚚️transport/🧊️partition.ts",\n   "reference": "../../../⌨️command/⚙️runtime/🟦️.ts",\n   "contract": {\n    "en": "The retained Rust worker partition only names the command runtime to find its pointer in a sealed group and starts the sealed snapshot of that pointer as a child process; it never imports the runtime, and the runtime is the repo command line, which never runs an Nx task, so the runtime and everything only it reaches cannot change the bytes of a task.",\n    "de": "Die Aufteilung der zurückgehaltenen Rust-Worker benennt die Befehlslaufzeit nur, um ihren Zeiger in einer versiegelten Gruppe zu finden, und startet den versiegelten Schnappschuss dieses Zeigers als Kindprozess; sie importiert die Laufzeit nie, und die Laufzeit ist die Repo-Befehlszeile, die nie eine Nx-Task ausführt, daher können die Laufzeit und alles, was nur sie erreicht, die Bytes einer Task nicht ändern."\n   }\n  },\n')
hunk(E + '🔣️.json', '  {\n   "owner": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts",\n   "reference": "../../../📜️script.ts",\n   "contract": {\n    "en": "The disk recovery starts the repo build script as a child that runs a cache garbage collection or a cache reset target. That child only reclaims bytes and never runs an Nx task, so the script and everything only it reaches cannot change the bytes of a task.",\n    "de": "Die Plattenwiederherstellung startet das Repo-Build-Skript als Kindprozess, der eine Cache-Müllsammlung oder ein Cache-Zurücksetzen ausführt. Dieses Kind gibt nur Bytes frei und führt nie eine Nx-Task aus, daher können das Skript und alles, was nur es erreicht, die Bytes einer Task nicht ändern."\n   }\n  },\n', '')
hunk(E + '🔣️.json', ',\n  {\n   "owner": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛌️idle/⏲️loop/🟦️.ts",\n   "reference": "../../../📜️script.ts",\n   "contract": {\n    "en": "The idle compaction loop starts the repo build script as a detached maintenance child that compacts caches while the host is idle. That child never runs an Nx task, so the script and everything only it reaches cannot change the bytes of a task.",\n    "de": "Die Leerlauf-Verdichtungsschleife startet das Repo-Build-Skript als losgelösten Wartungs-Kindprozess, der Caches verdichtet, solange der Rechner ruht. Dieses Kind führt nie eine Nx-Task aus, daher können das Skript und alles, was nur es erreicht, die Bytes einer Task nicht ändern."\n   }\n  }', '')
hunk(E + '🧪️tests/🔣️.json', '  {\n   "role": "leases",\n   "select": {\n    "prefix": "🏗️build/🔒️leases/"\n   },\n   "generic": "unchanged",\n   "native": "unchanged"\n  },\n', '')
hunk(E + '🧪️tests/🔣️.json', '  {\n   "role": "doctor",\n   "select": {\n    "prefix": "🏗️build/🩺️doctor/"\n   },\n   "generic": "unchanged",\n   "native": "unchanged"\n  },\n', '')
hunk(E + '🧪️tests/🔣️.json', ' "spawnOnly": {\n  "mustLeave": [', ' "absent": [\n  "🏗️build/🔒️leases/",\n  "🏗️build/🩺️doctor/"\n ],\n "spawnOnly": {\n  "mustLeave": [')
hunk(E + '🧪️tests/🧬️schema/🔣️.json', '"edits",\n    "spawnOnly"', '"edits",\n    "absent",\n    "spawnOnly"')
hunk(E + '🧪️tests/🧬️schema/🔣️.json', '    "spawnOnly": {\n      "type": "object",', '    "absent": {\n      "type": "array",\n      "minItems": 1,\n      "items": {\n        "type": "string",\n        "minLength": 1\n      }\n    },\n    "spawnOnly": {\n      "type": "object",')
hunk(E + '🧪️tests/🟦️.ts', 'for(const family of families)expect(digestOf(root,family)).toBe(before[family]);\n', 'for(const family of families)expect(digestOf(root,family)).toBe(before[family]);\n for(const prefix of corpus.absent)expect(closure.files.filter(file=>file.startsWith(library+prefix)),prefix).toEqual([]);\n')
hunk(B + '📖️texts/🔣️.json', '    "remote-cache.remote-cache-observation-exceeded-its-bound": {\n      "en": "Remote-cache observation exceeded its bound",\n      "de": "Remote-Cache-Beobachtung hat ihre Grenze überschritten"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "remote-cache.closed-remote-cache-observation-invocation-required": {\n      "en": "Closed remote-cache observation invocation required",\n      "de": "Geschlossener Remote-Cache-Beobachtungsaufruf erforderlich"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "remote-cache.observation-failed": {\n      "en": "Remote-cache observation failed",\n      "de": "Beobachtung des Remote-Caches fehlgeschlagen"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "remote-execution.fleet-observation-timed-out": {\n      "en": "Fleet observation timed out",\n      "de": "Flottenbeobachtung hat das Zeitlimit erreicht"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "remote-execution.doctor-grow-unreadable-answer": {\n      "en": "{repo} doctor --grow: unreadable answer",\n      "de": "{repo} doctor --grow: unlesbare Antwort"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "snapshot.source-changed-during-snapshot-copy": {\n      "en": "Source changed during snapshot copy",\n      "de": "Quelle beim Kopieren geändert"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "snapshot.component-library-form": {\n      "en": "Component library form refused: {path}",\n      "de": "Bibliotheksform der Komponente abgelehnt: {path}"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "snapshot.component-manifest-path": {\n      "en": "Component manifest path refused: {path}",\n      "de": "Pfad des Komponenten-Manifests abgelehnt: {path}"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "bootstrap.exact-native-image-owner-port-required": {\n      "en": "Exact Native image owner port required",\n      "de": "Exakter Port des Native-Image-Eigentümers erforderlich"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "preflight.invalid-graph-cycle-observation": {\n      "en": "Invalid graph cycle observation",\n      "de": "Ungültige Graphzyklusbeobachtung"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "preflight.invalid-preflight-observation": {\n      "en": "Invalid preflight observation",\n      "de": "Ungültige Vorprüfungsbeobachtung"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "preflight.bounded-preflight-source-paths-required": {\n      "en": "Bounded preflight source paths required",\n      "de": "Begrenzte Vorprüfungsquellpfade erforderlich"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "preflight.bounded-preflight-reply-required": {\n      "en": "Bounded preflight reply required",\n      "de": "Begrenzte Vorprüfungsantwort erforderlich"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "preflight.bounded-preflight-request-required": {\n      "en": "Bounded preflight request required",\n      "de": "Begrenzte Vorprüfungsanfrage erforderlich"\n    },\n', '')
hunk(B + '📖️texts/🔣️.json', '    "land.overlay-file-changed-during-refresh": {', '    "land.overlay-dependency-link-target-changed": {\n      "en": "Overlay dependency link target changed",\n      "de": "Ziel der Overlay-Abhängigkeitsverknüpfung geändert"\n    },\n    "land.overlay-file-changed-during-refresh": {')
hunk(B + '🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs', '/** 🙋️ The typed fault `consent-blocked` of a blocked verdict:', 'const partKeyV1=Object.freeze({start:"resident.consent-blocked-part-start",read:"resident.consent-blocked-part-read",write:"resident.consent-blocked-part-write"});\n\n/** 🙋️ The typed fault `consent-blocked` of a blocked verdict:')
hunk(B + '🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs', 'step:fillV1(`resident.consent-blocked-part-${step}`,{},language)', 'step:fillV1(partKeyV1[step],{},language)')
hunk(B + '🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs', 'step:fillV1(`resident.consent-blocked-part-${fault.step}`,{},"en")', 'step:fillV1(partKeyV1[fault.step],{},"en")')
hunk(L + '⚡️caching/🚀️bootstrap/🛠️tools/🔗️activation/🧪️tests/🟦️.ts', 'import {withBuildTestInvocationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";', 'import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";')
hunk(L + '⚡️caching/🚀️bootstrap/🛠️tools/🔗️activation/🧪️tests/🟦️.ts', 'import fixture from "./🔣️.json";\n', 'import fixture from "./🔣️.json";\n\ndeclareBuildTestEnvelopeV1({owner:"test:tools-activation",maximumElapsedMilliseconds:180000,capabilities:{artifacts:true}});\n')
hunk(L + '⚡️caching/🚀️bootstrap/🛠️tools/🔗️activation/🧪️tests/🟦️.ts', 'root=await mkdtemp(join(artifacts,"act-")),base=join(root,".cache/b/t/m/nx"),selected=join(base,"b".repeat(64)),previous', 'root=await mkdtemp(join(native.realpathSync(artifacts),"act-")),base=join(root,".cache/b/t/m/nx"),selected=join(base,"b".repeat(64)),previous')
hunk(B + '🧪️tests/🕸️graph/🔌️nx-engine/🔬️source-guard/📜️child/🟨️.mjs', ' let refusal=null;try{api.nxBuildDependencyImplementationV1();}catch(error){refusal=error.message;}\n globalThis.semioSourceMutationV1=undefined;\n results.push({source:row.source,refusal,restored:api.nxBuildDependencyImplementationV1()===identity});\n}\n', ' const held=api.nxBuildDependencyImplementationV1()===identity,changed=api.nxBuildDependencyImplementationChangesV1();\n globalThis.semioSourceMutationV1=undefined;\n results.push({source:row.source,held,changed,restored:api.nxBuildDependencyImplementationChangesV1().length===0});\n}\n')
hunk(B + '🧪️tests/🕸️graph/🔌️nx-engine/🟦️.ts', 'test("private Nx implementation authority retains evaluated closure identity and current Source guards"', 'test("private Nx implementation authority retains evaluated closure identity and names every later Source edit without refusing"')
hunk(B + '🧪️tests/🕸️graph/🔌️nx-engine/🟦️.ts', 'as {source:string;refusal:string|null;restored:boolean}[];', 'as {source:string;held:boolean;changed:string[];restored:boolean}[];')
hunk(B + '🧪️tests/🕸️graph/🔌️nx-engine/🟦️.ts', 'for(const result of results){expect(result.refusal,result.source).toMatch(/Source changed|descriptor changed|concurrent/iu);', 'for(const result of results){expect(result.held,result.source).toBe(true);expect(result.changed,result.source).toEqual([join(library,result.source)]);')


def main():
    check = "--check" in sys.argv[1:]
    texts, originals, problems = {}, {}, []
    for path, old, new in HUNKS:
        if path not in texts:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                texts[path] = originals[path] = handle.read()
        text = texts[path]
        if (new and new in text) or (not new and old not in text):
            continue
        if text.count(old) != 1:
            problems.append(f"{path}: expected 1 of {old[:80]!r}, found {text.count(old)}")
            continue
        texts[path] = text.replace(old, new)
    for problem in problems:
        print(problem)
    if problems:
        sys.exit(1)
    for path, text in texts.items():
        if text == originals[path]:
            continue
        print(("would change " if check else "changed ") + path)
        if not check:
            with open(os.path.join(ROOT, path), "w", encoding="utf-8", newline="") as handle:
                handle.write(text)


main()
