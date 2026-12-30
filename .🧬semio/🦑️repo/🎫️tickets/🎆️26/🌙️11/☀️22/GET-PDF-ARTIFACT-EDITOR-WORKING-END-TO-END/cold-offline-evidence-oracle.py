"""🧮️ Independent neutral evaluator of the cold-origin evidence vectors."""
import copy
import json
import re
import sys

fixture = json.load(sys.stdin)
steps = ["seal-verified", "online-start", "online-canary", "online-release", "document-checkpoint", "online-browser-exited", "server-stopped", "host-canary-refused", "cold-browser-start", "context-offline", "browser-canary-refused", "cold-navigation", "offline-release", "document-restored", "offline-edit", "offline-save", "offline-browser-exited"]
markers = ["ColdOfflineBase", "First durable edit", "Second offline edit"]
def digest(value):
    return isinstance(value, str) and re.fullmatch(r"[a-f0-9]{64}", value) is not None

def assess(v):
    seal = v.get("seal") or {}
    if not digest(seal.get("generation")) or not digest(seal.get("siteSha256")): return "verified-release-seal-missing"
    if not v.get("onlineRelease") or not v.get("offlineRelease"): return "generation-witness-missing"
    net = v.get("network") or {}
    if net.get("scope") != "owned-loopback-origin" or net.get("protocol") != "cold-origin-canary/v1": return "origin-isolation-witness-missing"
    if any(not v.get(name) for name in ("before", "restored", "after")): return "document-custody-witness-missing"
    if v.get("events") != steps: return "invalid-phase-order"
    for key in ("onlineRelease", "offlineRelease"):
        row = v[key]
        if row.get("controlled") is not True or row.get("state") != "ready" or row.get("generation") != seal["generation"] or row.get("clientPin") != seal["generation"]: return "wrong-or-unready-generation"
    proc = v.get("process") or {}
    if any(not isinstance(proc.get(k), str) or not proc[k] for k in ("profile", "first", "second")) or proc["first"] == proc["second"] or any(proc.get(k) is not True for k in ("firstExited", "secondExited", "sameProfile")): return "browser-restart-not-proven"
    if any(net.get(k) is not True for k in ("onlineHostCanary", "onlineBrowserCanary", "serverStopped", "offlineHostRefused", "offlineBrowserRefused", "nonceFresh", "noStore", "offlineBeforeNavigation")): return "loopback-origin-not-proven-offline"
    before, restored, after = v["before"], v["restored"], v["after"]
    if not before.get("id") or not before.get("revision") or not digest(before.get("archiveSha256")) or any(restored.get(k) != before[k] for k in ("id", "revision", "archiveSha256")) or after.get("id") != before["id"] or not after.get("revision") or after["revision"] == before["revision"] or after.get("parentRevision") != before["revision"] or not digest(after.get("archiveSha256")): return "document-custody-mismatch"
    for stage, count in (("online", 2), ("offline", 3)):
        result = (v.get("readers") or {}).get(stage) or {}
        if result.get("stage") != stage: return "independent-pdf-reader-mismatch"
        for name in ("mupdf", "pypdf"):
            row = (result.get("readers") or {}).get(name) or {}
            if row.get("pages") != 1 or row.get("markers") != markers[:count]: return "independent-pdf-reader-mismatch"
    if v.get("onlineFilename") != "cold-offline.pdf" or v.get("offlineFilename") != "cold-offline.pdf": return "save-filename-mismatch"
    if v.get("error") or v.get("closeError") or v.get("faults") != 0 or v.get("droppedEvidence") != 0: return "browser-or-evidence-fault"
    return "pass"

result = []
for case in fixture["cases"]:
    value = copy.deepcopy(fixture["base"])
    if case["path"] is not None:
        parts = case["path"].split("."); target = value
        for key in parts[:-1]: target = target[key]
        target[parts[-1]] = case["value"]
    observed = assess(value)
    assert observed == case["expect"], (case["name"], observed, case["expect"])
    result.append(observed)
print(json.dumps(result))
