#!/usr/bin/env python3
"""🔓️ Oracle of the open file limit vectors: python's resource module raises the soft limit like the Rust module and checks the expected value of every vector. See https://docs.python.org/3/library/resource.html"""
import json, pathlib, sys

INF = "unlimited"


def num(value):
    return float("inf") if value == INF else value


def expected(vector):
    soft, hard = num(vector["soft"]), num(vector["hard"])
    cap = min(hard, num(vector["maxPerProcess"]) if vector["maxPerProcess"] is not None else float("inf"), vector["target"])
    raised = max(soft, cap)
    return INF if raised == float("inf") else int(raised)


def main():
    root = pathlib.Path(__file__).parent
    vectors = json.loads((root / "🧪️vectors.json").read_text(encoding="utf-8"))["vectors"]
    failed = [v["name"] for v in vectors if expected(v) != v["expected"]]
    if failed:
        print("mismatch:", ", ".join(failed))
        return 1
    try:
        import resource
        soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
        policy = json.loads((root / "🔣️policy.json").read_text(encoding="utf-8"))
        want = min(hard, policy["targetSoft"]) if hard != resource.RLIM_INFINITY else policy["targetSoft"]
        if soft < want:
            resource.setrlimit(resource.RLIMIT_NOFILE, (want, hard))
            print("live raise ok", resource.getrlimit(resource.RLIMIT_NOFILE)[0])
    except (ImportError, ValueError, OSError) as error:
        print("live raise skipped:", error)
    print("ok", len(vectors))
    return 0


sys.exit(main())
