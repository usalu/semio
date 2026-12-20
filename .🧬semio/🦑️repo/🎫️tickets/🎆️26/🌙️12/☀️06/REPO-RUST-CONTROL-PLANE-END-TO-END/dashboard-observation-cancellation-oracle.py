"""🛑️ Replay the Fleet saved-observation stop fixture with an independent reader."""

import io
import json
from pathlib import Path


FIXTURE = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📊️fleet/🧪️tests/🧫️fixtures/observation.json")


def replay(document, stop_on_check):
    checks = 0

    def cancelled():
        nonlocal checks
        checks += 1
        return stop_on_check is not None and checks >= stop_on_check

    if cancelled():
        return None, checks
    with io.BytesIO(document) as reader:
        pages = []
        while not cancelled():
            page = reader.read(8192)
            if not page:
                if cancelled():
                    return None, checks
                observation = json.loads(b"".join(pages))
                return (None if cancelled() else observation["snapshot"]), checks
            pages.append(page)
    return None, checks


if __name__ == "__main__":
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    document = json.dumps(fixture["observation"]).encode()
    for case in fixture["cancellation"]:
        observation, checks = replay(document, case["stopOnCheck"])
        assert (observation is not None) == case["visible"], case["name"]
        if case["stopOnCheck"] is not None:
            assert checks == case["stopOnCheck"], case["name"]
    print(f"Python verified {len(fixture['cancellation'])} saved-observation cancellation cases")
