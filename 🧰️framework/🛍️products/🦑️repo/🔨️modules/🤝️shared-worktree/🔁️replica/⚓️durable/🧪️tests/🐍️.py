"""🐍️ Independent oracle of crash durability: decides every case of `🔣️.json` from the bytes alone (sha256 and NUL test of its own, standard library only) and renders the findings from the text catalogue; prints the verdicts and findings as JSON so the TypeScript and Rust tests compare them.

Usage: python -I 🐍️.py <fixture> <texts>
"""
import hashlib
import json
import sys


def content(spec):
    return b"\0" * spec.get("zero", 0) + spec.get("text", "").encode("utf-8")


def verdict(recorded, observed):
    if recorded is None or recorded["operation"] != "put":
        return "publish"
    before = content(recorded.get("content", {}))
    if hashlib.sha256(before).digest() == hashlib.sha256(observed).digest() and len(before) == len(observed):
        return "unchanged"
    torn = len(before) > 0 and len(observed) == len(before) and observed.count(0) == len(observed)
    return "restore" if torn else "publish"


def finding(texts, origin, torn):
    message = texts["messages"]["finding.torn-restored"]
    values = {"count": str(torn["count"]), "paths": ", ".join(torn["sample"])}
    render = lambda language: message[language].replace("{count}", values["count"]).replace("{paths}", values["paths"])
    return {"version": 1, "kind": "torn-restored", "origin": origin, "reason": "all-nul", "count": torn["count"], "sinceMs": torn["sinceMs"], "sample": torn["sample"], "en": render("en"), "de": render("de")}


def main():
    fixture = json.load(open(sys.argv[1], encoding="utf-8"))
    texts = json.load(open(sys.argv[2], encoding="utf-8"))
    sys.stdout.buffer.write(json.dumps({
        "verdicts": {case["name"]: verdict(case["recorded"], content(case["observed"])) for case in fixture["cases"]},
        "findings": {case["name"]: finding(texts, case["origin"], case["torn"]) for case in fixture["findings"]},
    }, ensure_ascii=False).encode("utf-8"))


if __name__ == "__main__":
    main()
