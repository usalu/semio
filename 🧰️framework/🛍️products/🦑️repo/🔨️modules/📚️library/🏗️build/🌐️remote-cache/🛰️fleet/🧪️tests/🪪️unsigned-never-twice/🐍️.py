"""🪪️ Independent model of a fleet client that has no workspace root: it sends unsigned only until it knows that the cache demands a signature, signs with the identity of the checkout it finds, and otherwise keeps the request. Reads the vectors from stdin and writes {"results": [...]}.
Der unabhängige Rechner eines Flotten-Clients ohne Arbeitsverzeichnis."""
import json
import sys


def run(requests, case):
    knows = case["signed"]
    unsigned = signed = unsent = 0
    for _ in range(requests):
        if knows:
            if case["checkout"]:
                signed += 1
            else:
                unsent += 1
            continue
        unsigned += 1
        knows = True
        if case["checkout"]:
            signed += 1
    return {"unsignedArrivals": unsigned, "signedArrivals": signed, "unsent": unsent}


given = json.load(sys.stdin)
json.dump({"results": [run(given["requests"], case) for case in given["cases"]]}, sys.stdout)
