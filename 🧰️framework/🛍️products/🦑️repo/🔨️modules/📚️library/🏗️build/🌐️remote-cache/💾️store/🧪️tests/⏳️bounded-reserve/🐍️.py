"""⏳️ Independent model of the eviction a crawling collection has to reach over several runs: a collection starts while what is held exceeds the bound and removes down to at most nine tenths of it, so a collection that was cut may leave anything between the two. Reads the vectors from stdin and writes {"fewestEntries": n, "mostEntries": m}.
Der unabhängige Rechner für die Räumung, die eine kriechende Sammlung in mehreren Läufen erreichen muss."""
import json
import sys

given = json.load(sys.stdin)
size, bound = given["entryBytes"], given["crawl"]["boundBytes"]
json.dump({"fewestEntries": (bound * 9 // 10) // size, "mostEntries": bound // size}, sys.stdout)
