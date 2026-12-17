"""🧾 Assemble local Process conformance evidence after the caller verifies each browser report."""
import re


def verify_process_conformance(value, expected):
    """🔎 Check the neutral evidence shape and exact caller-supplied identity and matrix."""
    if not isinstance(value, dict) or set(value) != {"version", "nonce", "worker", "sourceDigest", "runId", "profileId", "generation", "bundleSha256", "componentSha256", "cases"}:
        return False
    def hexdigest(item, size):
        return isinstance(item, str) and re.fullmatch("[a-f0-9]{" + str(size) + "}", item) is not None
    def name(item):
        return isinstance(item, str) and 0 < len(item) <= 128
    nonce = value["nonce"]
    if type(value["version"]) is not int or value["version"] != 1 or not isinstance(nonce, str) or re.fullmatch("[a-f0-9]{32,64}", nonce) is None or not name(value["worker"]) or not name(value["profileId"]):
        return False
    if not all(hexdigest(value[key], 64) for key in ("sourceDigest", "generation", "bundleSha256", "componentSha256")) or not hexdigest(value["runId"], 32):
        return False
    if any(value[key] != expected.get(key) for key in ("nonce", "worker", "sourceDigest")):
        return False
    cases = value["cases"]
    if not isinstance(cases, list) or len(cases) != 8:
        return False
    pairs = set()
    for case in cases:
        if not isinstance(case, dict) or set(case) != {"journey", "locale", "reportSha256"} or case["journey"] not in ("edit", "cross-undo", "concurrent", "reconnect") or case["locale"] not in ("en", "de") or not hexdigest(case["reportSha256"], 64):
            return False
        pairs.add((case["journey"], case["locale"]))
    return len(pairs) == 8


def assemble_local_process_conformance(retained, publication, cases, nonce, worker):
    """🧩 Bind already verified case hashes to a retained session and its checked publication."""
    pointer = publication["pointer"]
    if retained["sourceDigest"] != pointer["sourceCutDigest"] or retained.get("catalogProfileId") != pointer["profileId"] or publication["generation"] != pointer["generationId"] or publication["bundleSha256"] != pointer["bundleSha256"]:
        raise ValueError("Retained session and Process publication disagree")
    evidence = {"version": 1, "nonce": nonce, "worker": worker, "sourceDigest": retained["sourceDigest"], "runId": retained["runId"], "profileId": retained["catalogProfileId"], "generation": publication["generation"], "bundleSha256": publication["bundleSha256"], "componentSha256": publication["processComponentSha256"], "cases": cases}
    if not verify_process_conformance(evidence, {"nonce": nonce, "worker": worker, "sourceDigest": retained["sourceDigest"]}):
        raise ValueError("Invalid complete Process conformance evidence")
    return evidence
