"""🥡 Independent oracle for the per-unit compiler temporary directory: the first characters of the SHA-256 of each output directory, computed with hashlib.
usage: python3 -I 🐍️.py   reads {"digestCharacters": n, "cases": [{"outDirectory": ...}]} on stdin, prints the directory names as a JSON list"""
import hashlib, json, sys
corpus = json.load(sys.stdin)
print(json.dumps([hashlib.sha256(row["outDirectory"].encode("utf8")).hexdigest()[: corpus["digestCharacters"]] for row in corpus["cases"]]))
