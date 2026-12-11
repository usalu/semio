"""🧩️ Inserts the `script` kind, the interpreter identities and `memorySwapHardBasisPoints` into the warden schema by text, so the authored layout stays."""
import json, pathlib, subprocess, sys

root = pathlib.Path(__file__).resolve().parents[8]
schema = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json"
built = json.loads(subprocess.run([sys.executable, "-I", str(pathlib.Path(__file__).with_name("script-kind.py"))], check=True, capture_output=True, text=True).stdout)
text = schema.read_text(encoding="utf8")
dump = lambda value: json.dumps(value, ensure_ascii=False)

kind = {
    "name": "script",
    "rank": 57,
    "pattern": built["pattern"],
    "actions": ["cancel"],
    "signal": "SIGTERM",
    "scope": "tree",
    "capMegabytes": 4096,
    "capBasisPoints": 2500,
    "admission": 512,
    "source": "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json",
}
stage_end = '          "source": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🏃️wrapper/🟦️.ts"\n        }\n      ]\n    },\n    "Roots"'
assert text.count(stage_end) == 1 and '"name": "script"' not in text
block = "\n".join("        " + line for line in json.dumps(kind, ensure_ascii=False, indent=2).split("\n"))
text = text.replace(stage_end, stage_end.replace('\n        }\n      ]', '\n        },\n' + block + '\n      ]'))

cargo = '        "^(?:\\\\S*/)?(?:cargo|rustc|rustdoc|clippy-driver)(?:\\\\.exe)?\\\\s.*<workspace>/"\n      ]'
assert text.count(cargo) == 1, "identities anchor"
text = text.replace(cargo, cargo[:-8] + ",\n" + ",\n".join("        " + dump(item) for item in built["identities"]) + "\n      ]")

full = '        "memorySwapFullBasisPoints": 8500,\n'
assert text.count(full) == 1 and "memorySwapHardBasisPoints" not in text
text = text.replace(full, full + '        "memorySwapHardBasisPoints": 10000,\n')

en = " Coverage and hard swap law of 2026-12-10 (the WindowServer watchdog ended the login session twice, at 07:23 and 12:06, with 140 to 173 bun processes holding 23.5 GB of footprint and 31 GB of swap on a 16 GB host, while the warden logged that the host was short by up to 12 GB but nothing it manages could relieve it: the agents ran `bun <script>.ts` and python scripts directly, which matched a root but no kind): every interpreter (bun, node, deno, python) that runs a script file or a python module below a root or an identity (an interpreter whose command line names a workspace path, a python of a workspace environment) and that no earlier kind names is a `script` subject with `admission`, so it holds a grant of the capacity gate or is unadmitted and ended youngest first when the gate refuses it at guard or the host is at danger, and a refused unadmitted run is a victim of the memory safety law like any ungranted subject (only a run whose own process waits in the queue of the gate is sheltered); the repository launcher `script.ts`, the repository modules and the reapers are no script. A swap in use at or above memorySwapHardBasisPoints of the physical memory (10000: the size of the memory) while the OS pressure is at least warn is active pressure and memory that is short now, whatever the available memory reads (the incident read 3394 MB available above the low line with 31 GB swapped), and it ends work whoever owns the swap."
de = " Abdeckungs- und harte Swap-Regel vom 10.12.2026 (der WindowServer-Watchdog beendete die Anmeldesitzung zweimal, um 07:23 und 12:06, als 140 bis 173 Bun-Prozesse 23,5 GB Footprint und 31 GB Swap auf einem 16-GB-Host hielten, waehrend der Waechter protokollierte, dass dem Host bis zu 12 GB fehlten, aber nichts, was er verwaltet, ihn entlasten koenne: die Agenten starteten `bun <Skript>.ts` und Python-Skripte direkt, die eine Wurzel, aber keine Art trafen): jeder Interpreter (bun, node, deno, python), der unter einer Wurzel oder einer Identitaet (ein Interpreter, dessen Befehlszeile einen Workspace-Pfad nennt, ein Python einer Workspace-Umgebung) eine Skriptdatei oder ein Python-Modul ausfuehrt und den keine fruehere Art benennt, ist ein Subjekt der Art `script` mit `admission`: er haelt eine Zusage des Kapazitaetstors oder ist unzugelassen und wird, den juengsten zuerst, beendet, wenn das Tor ihn in der Wache ablehnt oder der Host in Gefahr ist, und ein abgelehnter unzugelassener Lauf ist ein Opfer des Speichersicherheitsgesetzes wie jedes Subjekt ohne Zusage (nur ein Lauf, dessen eigener Prozess in der Warteschlange des Tors wartet, ist geschuetzt); der Repository-Starter `script.ts`, die Repository-Module und die Reaper sind kein Skript. Ein belegter Swap ab memorySwapHardBasisPoints des physischen Speichers (10000: die Groesse des Speichers) bei mindestens Druckwarnung des Betriebssystems ist aktiver Druck und jetzt knapper Speicher, was der verfuegbare Speicher auch liest (der Vorfall las 3394 MB verfuegbar ueber der unteren Linie bei 31 GB Swap), und er beendet Arbeit, wem der Swap auch gehoert."
data = json.loads(text)
policy = data["definitions"]["Policy"]
assert en not in policy["description"]
for key, extra in (("description", en), ("descriptionDe", de)):
    old = dump(policy[key])
    assert text.count(old) == 1, key
    text = text.replace(old, dump(policy[key] + extra))
json.loads(text)
schema.write_text(text, encoding="utf8")
print("schema updated")
