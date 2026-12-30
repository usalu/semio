"""🔎 Independently check the neutral fresh notice cases."""
import json
from pathlib import Path
here = Path(__file__).parent
cases = json.loads((here / "editor-hidden-notice-cases.json").read_text())
fixture = json.loads((here / "editor-hidden-fixture.json").read_text())
for case in cases:
    expected = fixture["locales"][case["locale"]]["hidden"]
    messages = [event.partition("|")[2] for event in case["events"][case["before"]:]]
    actual = any(message.startswith(expected) for message in messages) and expected in case["visible"]
    assert actual is case["expected"], case["id"]
print("independent fresh notice oracle: pass")
