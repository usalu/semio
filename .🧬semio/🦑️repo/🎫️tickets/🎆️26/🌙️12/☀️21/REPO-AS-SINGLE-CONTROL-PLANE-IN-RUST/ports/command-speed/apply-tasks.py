"""🗂️ The remote cache key space "nx" becomes "tasks" everywhere at once: store, server, claims, client counters, schemas, fixtures, metric ids. Old `nx` entries, claims and counter files are not read. The Nx tool, its `/v1/cache` protocol and its `nx*` names stay. Exact hunks with exact counts; nothing is written when one no longer fits. Usage: python3 apply-tasks.py [--check]"""
import os, sys

ROOT = os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
P = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
M = "🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/"
L = P + "📚️library/"
B = L + "🏗️build/"
C = B + "🌐️remote-cache/"
F = L + "⚡️caching/🚀️bootstrap/🛰️fleet-fetch/"
HUNKS = []


def hunk(path, old, new, count=1):
    HUNKS.append((path, old, new, count))


hunk(C + '💾️store/🟦️.ts', 'Bazel action results, Bazel content blobs and Nx task archives', 'Bazel action results, Bazel content blobs and task archives', 1)
hunk(C + '💾️store/🟦️.ts', '{ac:"ac",cas:"cas",nx:"nx"}', '{ac:"ac",cas:"cas",tasks:"tasks"}', 1)
hunk(C + '💾️store/🟦️.ts', 'nx:/^[a-z0-9_-]{1,128}$/u}', 'tasks:/^[a-z0-9_-]{1,128}$/u}', 1)
hunk(C + '💾️store/🟦️.ts', '(Nx entries reference their host store body)', '(task entries reference their host store body)', 1)
hunk(C + '💾️store/🟦️.ts', 'REMOTE_CACHE_KINDS_V1.nx&&', 'REMOTE_CACHE_KINDS_V1.tasks&&', 1)
hunk(C + '💾️store/🟦️.ts', 'kind==="ac"||kind==="nx"', 'kind==="ac"||kind==="tasks"', 1)
hunk(C + '💾️store/🟦️.ts', 'every action result and Nx entry whose', 'every action result and task entry whose', 1)
hunk(C + '💾️store/🟦️.ts', 'kind!=="ac"&&kind!=="nx"', 'kind!=="ac"&&kind!=="tasks"', 1)
hunk(C + '🖥️server/🟦️.ts', 'nx:row()}', 'tasks:row()}', 1)
hunk(C + '🖥️server/🟦️.ts', 'nx:counters.nx,', 'tasks:counters.tasks,', 1)
hunk(C + '🖥️server/🟦️.ts', 'nx:kind(NX_KIND)', 'tasks:kind(NX_KIND)', 1)
hunk(C + '🖥️server/🟦️.ts', 'const NX_KIND=REMOTE_CACHE_KINDS_V1.nx;', 'const NX_KIND=REMOTE_CACHE_KINDS_V1.tasks;', 1)
hunk(C + '🖥️server/🟦️.ts', 'NX_KIND', 'TASKS_KIND', 11)
hunk(C + '🖥️server/🟦️.ts', 'nxHash', 'taskHash', 4)
hunk(C + '🖥️server/🧬️schema/🔣️.json', '["ac", "cas", "nx"]', '["ac", "cas", "tasks"]', 1)
hunk(C + '🖥️server/🧬️schema/🔣️.json', '"nx": {"$ref": "#/definitions/Counter"}', '"tasks": {"$ref": "#/definitions/Counter"}', 1)
hunk(C + '🖥️server/🧪️tests/🟦️.ts', "return ('nx',s,", "return ('tasks',s,", 1)
hunk(C + '🖥️server/🧪️tests/🟦️.ts', '"nx:200","nx:409"', '"tasks:200","tasks:409"', 1)
hunk(C + '🖥️server/🧪️tests/🟦️.ts', 'row[0]==="nx"', 'row[0]==="tasks"', 1)
hunk(C + '🖥️server/🧪️tests/🟦️.ts', 'main/nx/', 'main/tasks/', 1)
hunk(C + '🎟️claims/🟦️.ts', 'export type ClaimKindV1="ac"|"nx";', 'export type ClaimKindV1="ac"|"tasks";', 1)
hunk(C + '🎟️claims/🧬️schema/🔣️.json', '"kinds": ["ac", "nx"],', '"kinds": ["ac", "tasks"],', 1)
hunk(C + '🎟️claims/🧬️schema/🔣️.json', '"Kind": { "enum": ["ac", "nx"] },', '"Kind": { "enum": ["ac", "tasks"] },', 1)
hunk(C + '🎟️claims/🧪️tests/🧫️fixtures/🔣️.json', 'claim/nx/', 'claim/tasks/', 6)
hunk(C + '🎟️claims/🧪️tests/🧫️fixtures/🔣️.json', '"kind": "nx"', '"kind": "tasks"', 3)
hunk(C + '🎟️claims/🧪️tests/🟦️.ts', '"main","nx"', '"main","tasks"', 7)
hunk(C + '🎟️claims/🧪️tests/🟦️.ts', '"m","nx"', '"m","tasks"', 22)
hunk(C + '🎟️claims/🧪️tests/🟦️.ts', '"other","nx"', '"other","tasks"', 1)
hunk(C + '🎟️claims/🧪️tests/🟦️.ts', '["ac","nx"]', '["ac","tasks"]', 1)
hunk(C + '🎟️claims/🧪️tests/🟦️.ts', 'claim/nx/', 'claim/tasks/', 1)
hunk(C + '🏷️retention/🟦️.ts', 'kind:"ac"|"cas"|"nx"', 'kind:"ac"|"cas"|"tasks"', 1)
hunk(C + '🏷️retention/🟦️.ts', 'if(kind==="nx")', 'if(kind==="tasks")', 1)
hunk(C + '🗂️index/🟦️.ts', 'Object.freeze(["ac","cas","nx","other"] as const)', 'Object.freeze(["ac","cas","tasks","other"] as const)', 1)
hunk(C + '🗂️index/🟦️.ts', '(`ac`, `cas`, `nx` or `other`)', '(`ac`, `cas`, `tasks` or `other`)', 1)
hunk(C + '🧹️collector/🟦️.ts', 'kind!=="ac"&&kind!=="nx"', 'kind!=="ac"&&kind!=="tasks"', 1)
hunk(C + '🛰️fleet/🧮️client-counters/🟦️.ts', '(`ac`, `cas`, `nx`)', '(`ac`, `cas`, `tasks`)', 1)
hunk(C + '🛰️fleet/🧮️client-counters/🟦️.ts', '"ac"|"cas"|"nx";', '"ac"|"cas"|"tasks";', 1)
hunk(C + '🛰️fleet/🧮️client-counters/🟦️.ts', '["ac","cas","nx"]', '["ac","cas","tasks"]', 1)
hunk(C + '🛰️fleet/🧮️client-counters/🟦️.ts', 'kind="nx";', 'kind="tasks";', 1)
hunk(C + '🛰️fleet/🧮️client-counters/🧪️tests/🐍️.py', 'kind = "nx"', 'kind = "tasks"', 1)
hunk(C + '🛰️fleet/🧮️client-counters/🧪️tests/🔣️.json', '"kind": "nx"', '"kind": "tasks"', 2)
hunk(C + '🛰️fleet/\U0001faaa️identity/🧬️schema/🔣️.json', '"kind": { "enum": ["ac", "cas", "nx"] }', '"kind": { "enum": ["ac", "cas", "tasks"] }', 1)
hunk(C + '🛰️fleet/🧪️tests/🟦️.ts', '{counters:{nx:Record', '{counters:{tasks:Record', 1)
hunk(C + '🛰️fleet/🧪️tests/🟦️.ts', '.counters.nx[kind]', '.counters.tasks[kind]', 1)
hunk(C + '🛰️fleet/🧪️tests/🟦️.ts', 'groups.nx)', 'groups.tasks)', 1)
hunk(C + '🧭️peers/🧪️tests/🟦️.ts', '"ac"|"cas"|"nx"', '"ac"|"cas"|"tasks"', 1)
hunk(C + '🧶️nx/🚦️single-flight/🟦️.ts', 'claim/nx/', 'claim/tasks/', 2)
hunk(C + '🪢️nx-slots/🟦️.ts', '{kind:"nx" as const,', '{kind:"tasks" as const,', 1)
hunk(C + '🪢️nx-slots/🧪️tests/🟦️.ts', 'toEqual({kind:"nx",', 'toEqual({kind:"tasks",', 1)
hunk(B + '🪢️slots/🧬️schema/🔣️.json', '"kind": { "enum": ["ac", "nx"] }', '"kind": { "enum": ["ac", "tasks"] }', 1)
hunk(B + '🏃️execution/🧬️schema/🌐️remote-cache.json', '"required": ["ac", "cas", "nx"]', '"required": ["ac", "cas", "tasks"]', 1)
hunk(B + '🏃️execution/🧬️schema/🌐️remote-cache.json', '"nx": { "$ref": "#/definitions/Counter" }', '"tasks": { "$ref": "#/definitions/Counter" }', 1)
hunk(B + '🏃️execution/🧬️schema/🌐️remote-cache.json', '"kind": { "enum": ["ac", "cas", "nx"] }', '"kind": { "enum": ["ac", "cas", "tasks"] }', 1)
hunk(C + '🧪️tests/🟦️.ts', 'kind:"nx",key:"123"', 'kind:"tasks",key:"123"', 2)
hunk(C + '🧪️tests/🟦️.ts', 'status.counters.nx!', 'status.counters.tasks!', 1)
hunk(C + '🧪️tests/🟦️.ts', '"default","nx"', '"default","tasks"', 5)
hunk(C + '🧪️tests/🟦️.ts', '"main","nx"', '"main","tasks"', 4)
hunk(C + '🧪️tests/🟦️.ts', 'delete value.counters.nx;', 'delete value.counters.tasks;', 1)
hunk(C + '🏷️retention/🧪️tests/🟦️.ts', '"main","nx"', '"main","tasks"', 12)
hunk(C + '🏷️retention/🧪️tests/🟦️.ts', 'main/nx/', 'main/tasks/', 5)
hunk(C + '🏷️retention/🧪️tests/🟦️.ts', 'main\\/nx\\/', 'main\\/tasks\\/', 1)
hunk(C + '🏷️retention/🧪️tests/🟦️.ts', '{kind:"nx",', '{kind:"tasks",', 2)
hunk(C + '🏷️retention/🧪️tests/🔗️restorable/🟦️.ts', '"main","nx"', '"main","tasks"', 9)
hunk(C + '🏷️retention/🧪️tests/🔗️restorable/🟦️.ts', '(r,"nx",', '(r,"tasks",', 7)
hunk(C + '🏷️retention/🧪️tests/🔗️restorable/🟦️.ts', '"ac"|"cas"|"nx"', '"ac"|"cas"|"tasks"', 1)
hunk(C + '🏷️retention/🧪️tests/🔗️restorable/🟦️.ts', '"ac"|"nx"', '"ac"|"tasks"', 2)
hunk(C + '🏷️retention/🧪️tests/🔗️restorable/🟦️.ts', 'kind==="nx"', 'kind==="tasks"', 2)
hunk(C + '🏷️retention/🧪️tests/🔗️restorable/🟦️.ts', '{kind:"nx",', '{kind:"tasks",', 1)
hunk(C + '🏷️retention/🧪️tests/🪦️tombstones/🟦️.ts', '"main","nx"', '"main","tasks"', 2)
hunk(C + '🧹️collector/🧪️tests/🟦️.ts', '"main","nx"', '"main","tasks"', 4)
hunk(C + '🧹️collector/🧪️tests/🟦️.ts', 'main/nx/', 'main/tasks/', 1)
hunk(C + '🧹️collector/📊️usage/🧪️tests/cases.json', '"zweite/nx/', '"zweite/tasks/', 1)
hunk(C + '📐️blob-bound/🧪️tests/🟦️.ts', '"main","nx"', '"main","tasks"', 4)
hunk(C + '📐️blob-bound/🧪️tests/🟦️.ts', 'main/nx/', 'main/tasks/', 1)
hunk(C + '📐️blob-bound/🛡️graph-class/🧪️tests/🟦️.ts', '"main","nx"', '"main","tasks"', 3)
hunk(C + '📐️blob-bound/🛡️graph-class/🧪️tests/🟦️.ts', 'main/nx/', 'main/tasks/', 1)
hunk(C + '💾️store/🧪️tests/📸️restart/🟦️.ts', '"main","nx"', '"main","tasks"', 1)
hunk(C + '💾️store/🧪️tests/📸️restart/🟦️.ts', 'main/nx/', 'main/tasks/', 1)
hunk(C + '💾️store/🧪️tests/🔄️incremental/🟦️.ts', '"main","nx"', '"main","tasks"', 1)
hunk(C + '💾️store/🧪️tests/🔄️incremental/🟦️.ts', 'main/nx/', 'main/tasks/', 1)
hunk(C + '📸️snapshot/🧪️tests/🧫️cases.json', 'main/nx/', 'main/tasks/', 1)
hunk(C + '📊️status/🧪️tests/🔣️cases.json', 'main/nx/', 'main/tasks/', 2)
hunk(C + '📊️status/🧪️tests/🔣️server.json', '"nx": {"hits"', '"tasks": {"hits"', 1)
hunk(B + '🗄️cas/🧪️tests/🟦️.ts', '"main","nx"', '"main","tasks"', 8)
hunk(B + '🌐️remote-execution/🛰️sidecar/🧪️tests/🟦️.ts', 'claim/nx/', 'claim/tasks/', 1)
hunk(B + '🌐️remote-execution/🛰️sidecar/🧪️tests/🟦️.ts', '{kind:"nx",', '{kind:"tasks",', 1)
hunk(B + '🌐️remote-execution/🛰️sidecar/📈️metrics/🧪️tests/🟦️.ts', ',nx:{misses:3,', ',tasks:{misses:3,', 1)
hunk(F + '🎟️work-claim/🟦️.ts', 'claim/nx/', 'claim/tasks/', 2)
hunk(F + '🎟️work-claim/🧪️tests/🟦️.ts', 'claim/nx/', 'claim/tasks/', 3)
hunk(F + '📦️install/🟦️.ts', 'claim/nx/', 'claim/tasks/', 2)
hunk(F + '🧪️tests/📣️claim-wait/🟦️.ts', 'claim/nx/', 'claim/tasks/', 2)
hunk(M + '📇️catalogue/🔣️.json', '"cache.remote.nx.', '"cache.remote.tasks.', 3)
hunk(M + '📇️catalogue/🔣️.json', '"Remote cache Nx hits"', '"Remote cache task hits"', 1)
hunk(M + '📇️catalogue/🔣️.json', '"Treffer beim Nx-Remote-Cache"', '"Treffer für Aufgaben im Remote-Cache"', 1)
hunk(M + '📇️catalogue/🔣️.json', '"Remote cache Nx misses"', '"Remote cache task misses"', 1)
hunk(M + '📇️catalogue/🔣️.json', '"Fehlgriffe beim Nx-Remote-Cache"', '"Fehlgriffe für Aufgaben im Remote-Cache"', 1)
hunk(M + '📇️catalogue/🔣️.json', '"Remote cache Nx puts"', '"Remote cache task puts"', 1)
hunk(M + '📇️catalogue/🔣️.json', '"Gespeicherte Nx-Remote-Cache-Einträge"', '"Gespeicherte Aufgaben im Remote-Cache"', 1)
hunk(M + '📇️catalogue/🗜️runtime/🔣️.json', '"cache.remote.nx.', '"cache.remote.tasks.', 3)
hunk(M + '📇️catalogue/🗜️runtime/🔣️.json', '"Remote cache Nx hits"', '"Remote cache task hits"', 1)
hunk(M + '📇️catalogue/🗜️runtime/🔣️.json', '"Treffer beim Nx-Remote-Cache"', '"Treffer für Aufgaben im Remote-Cache"', 1)
hunk(M + '📇️catalogue/🗜️runtime/🔣️.json', '"Remote cache Nx misses"', '"Remote cache task misses"', 1)
hunk(M + '📇️catalogue/🗜️runtime/🔣️.json', '"Fehlgriffe beim Nx-Remote-Cache"', '"Fehlgriffe für Aufgaben im Remote-Cache"', 1)
hunk(M + '📇️catalogue/🗜️runtime/🔣️.json', '"Remote cache Nx puts"', '"Remote cache task puts"', 1)
hunk(M + '📇️catalogue/🗜️runtime/🔣️.json', '"Gespeicherte Nx-Remote-Cache-Einträge"', '"Gespeicherte Aufgaben im Remote-Cache"', 1)
hunk(M + '🛰️collector/🟦️.ts', '"cache.remote.nx.', '"cache.remote.tasks.', 3)
hunk(M + '🛰️collector/🟦️.ts', 'count("nx",', 'count("tasks",', 3)
hunk(M + '🛰️collector/🟦️.ts', '["ac","cas","nx"]', '["ac","cas","tasks"]', 1)
hunk(M + '🛰️collector/🧬️schema/🔣️.json', '"cache.remote.nx.', '"cache.remote.tasks.', 3)
hunk(M + '🛰️collector/🧪️tests/🟦️.ts', '"cache.remote.nx.', '"cache.remote.tasks.', 2)
hunk(M + '🛰️collector/🧪️tests/🟦️.ts', ',nx:{hits:', ',tasks:{hits:', 2)
hunk(P + '🎛️dashboard/🧬️schema/📊️fleet/🔣️.json', '"cache.remote.nx.', '"cache.remote.tasks.', 3)
hunk(P + '🎛️dashboard/🧬️schema/📊️fleet/🗜️runtime/🔣️.json', '"cache.remote.nx.', '"cache.remote.tasks.', 3)
hunk(B + '🚢️fleet-status/🧬️schema/🔣️.json', '"cache.remote.nx.', '"cache.remote.tasks.', 3)
hunk(B + '🚢️fleet-status/🧬️schema/🗜️runtime/🔣️.json', '"cache.remote.nx.', '"cache.remote.tasks.', 6)


def main():
    check = "--check" in sys.argv[1:]
    texts, originals, problems = {}, {}, []
    for path, old, new, count in HUNKS:
        if path not in texts:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                texts[path] = originals[path] = handle.read()
        text = texts[path]
        if old not in text and text.count(new) >= count:
            continue
        if text.count(old) != count:
            problems.append(f"{path}: expected {count} of {old[:80]!r}, found {text.count(old)}")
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
