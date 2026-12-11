"""Ready patch (not applied): documents the progress guarantee in the policy schema description of `memory.pressureCharge`, English and German. Usage: python3 cj-schema-guarantee-patch.py [--apply]. Without --apply it only checks that the anchor is unique and prints the new text. Changing `Policy` changes the contract of the installed binary: apply only when the coordinator says so, then reinstall."""
import glob
import sys

PATH = glob.glob("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json")[0]
EN_ANCHOR = "so admission refuses before the warden cancels. DE:"
EN_ADD = "so admission refuses before the warden cancels. Progress guarantee: when no grant of ours is running, no warden hold applies and the charge lowered the available memory, the oldest request that waits on memory is admitted (reason `fits`) if it fits the sampled available memory above the floor, so a host whose swap and compressed pages are parked never starves its queue. DE:"
DE_ANCHOR = "damit sie nie grosszuegiger ist als der Speicherwaechter.\""
DE_ADD = "damit sie nie grosszuegiger ist als der Speicherwaechter. Fortschrittsgarantie: Laeuft keine eigene Zusage, gilt keine Waechter-Sperre und hat die Belastung den verfuegbaren Speicher gesenkt, wird die aelteste auf Speicher wartende Anfrage zugelassen (Grund `fits`), wenn sie in den gemessenen verfuegbaren Speicher oberhalb der Untergrenze passt; so verhungert die Warteschlange eines Hosts mit geparktem Swap und komprimierten Seiten nie.\""
text = open(PATH, encoding="utf8").read()
for anchor in (EN_ANCHOR, DE_ANCHOR):
    if text.count(anchor) != 1:
        sys.exit(f"anchor not unique ({text.count(anchor)}): {anchor[:60]}")
patched = text.replace(EN_ANCHOR, EN_ADD).replace(DE_ANCHOR, DE_ADD)
if "--apply" in sys.argv:
    open(PATH, "w", encoding="utf8").write(patched)
    print("applied")
else:
    print("dry run ok: both anchors unique;", len(patched) - len(text), "characters would be added")
