"""🌧️ Independent portable weather mutation and reversal."""
from copy import deepcopy

KIND = "set-portable-weather"
VECTOR_ROOTS = {
    "set-portable-weather-captures": "shared://🧬️mutations/🔋️model/🌧️set-portable-weather/✅️captures",
    "set-portable-weather-refuses": "shared://🧬️mutations/🔋️model/🌧️set-portable-weather/⛔️refuses",
}


def valid_link(link):
    if link is None:
        return True
    target = link.get("target", {})
    dialect = target.get("dialect", {})
    pin = link.get("pin", {})
    if not all(isinstance(value, str) and value for value in (target.get("artifactId"), dialect.get("artifactKind"), dialect.get("standard"), dialect.get("subset"), link.get("role"))):
        return False
    if pin.get("kind") == "head":
        return True
    if pin.get("kind") == "checkpoint":
        return bool(pin.get("id", ""))
    if pin.get("kind") == "snapshot":
        blob = pin.get("blob", {})
        return bool(blob.get("hash", "")) and isinstance(blob.get("size"), int) and blob["size"] >= 0 and bool(blob.get("mediaType", ""))
    return False


def valid_capture(capture):
    if capture is None:
        return True
    link = capture.get("link")
    if not isinstance(link, dict) or not valid_link(link) or link.get("pin", {}).get("kind") == "head":
        return False
    return link.get("role") == "weather" and link["target"]["dialect"] == {"artifactKind": "s.stdio.epw", "standard": "energyplus", "subset": "*"} and isinstance(capture.get("source"), str) and len(capture["source"].encode("utf-8")) <= 8 * 1024 * 1024


def apply(snapshot, mutation):
    link, capture = mutation.get("weatherLink"), mutation.get("portableWeather")
    if not all((valid_link(link), valid_capture(capture), valid_link(snapshot.get("weatherLink")), valid_capture(snapshot.get("portableWeather")))):
        return deepcopy(snapshot), {}, {"status": "rejected", "code": "mutation.invariant", "path": ["weatherLink"]}
    if link == snapshot.get("weatherLink") and capture == snapshot.get("portableWeather"):
        return deepcopy(snapshot), {}, {"status": "no-op", "messages": [{"level": "warning", "code": "mutation.no-op"}]}
    after = deepcopy(snapshot)
    after["weatherLink"], after["portableWeather"] = deepcopy(link), deepcopy(capture)
    diff = {"weatherLink": {"kind": "attached", "link": deepcopy(link)} if link is not None else {"kind": "detached"}, "portableWeather": {"kind": "attached", "capture": deepcopy(capture)} if capture is not None else {"kind": "detached"}}
    return after, diff, {"status": "applied", "messages": []}


def inverse(snapshot, mutation):
    _, _, outcome = apply(snapshot, mutation)
    if outcome["status"] != "applied":
        return []
    return [{"mutation": "setPortableWeather", "weatherLink": deepcopy(snapshot.get("weatherLink")), "portableWeather": deepcopy(snapshot.get("portableWeather"))}]


def forward(snapshot, payload):
    """📤️ Reports the authored weather result in the feature adapter's vocabulary."""
    after, _, outcome = apply(snapshot, payload)
    return after, outcome


def reverse(snapshot, payload):
    """🔄️ Selects the inverse payload for the feature adapter."""
    return [(KIND, {"weatherLink": step["weatherLink"], "portableWeather": step["portableWeather"]})
            for step in inverse(snapshot, payload)]


VOCABULARY = {KIND: forward}
EXTRA_INVERT = {KIND: reverse}
