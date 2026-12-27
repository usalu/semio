"""📌️ Independent model of the judgement of a write into a store over its cap: the objects that live pins of holders name are counted once each and at most up to the bytes the census offers, the write is admitted when what remains of the offered bytes covers the shortfall (bytes held plus incoming less the cap). Reads the vectors from stdin and writes {"outcomes": [...]} in the order of the cases.
Der unabhängige Rechner für das Urteil über ein Schreiben in einen übervollen Speicher."""
import json
import sys


def judge(vectors, case):
    if case.get("measurementNeverEnds"):
        return "refused"
    named = {digest for pin in case["pins"] if pin["holder"] not in case["knownHolders"] for digest in pin["digests"]}
    pinned = min(case["offeredBytes"], sum(case["objects"][digest] for digest in named))
    shortfall = vectors["usedBytes"] + vectors["incomingBytes"] - vectors["capBytes"]
    return "admitted" if case["offeredBytes"] - pinned >= shortfall else "refused"


given = json.load(sys.stdin)
json.dump({"outcomes": [judge(given, case) for case in given["cases"]]}, sys.stdout)
