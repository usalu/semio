"""🐍️ Independent oracle of the contract pin: a pin equal to the sha256 of the embedded contract admits it; otherwise the live file must exist and be compatible with the embedded contract under the compatibility policy (the oracle of `../🤝️compatibility/🐍️.py`)."""
import hashlib, importlib.util, json, os
here = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("compatibility_oracle", os.path.join(here, "..", "🤝️compatibility", "🐍️.py"))
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
policy = json.load(open(oracle.POLICY, encoding="utf8"))
v = json.load(open(os.path.join(here, "🔣️.json"), encoding="utf8"))
digest = lambda text: hashlib.sha256(text.encode()).hexdigest()
assert digest(v["embedded"]) == v["embeddedSha256"]

def compatible(live):
    if live is None: return False
    if live == v["embedded"]: return True
    try: return oracle.compatible(policy, json.loads(v["embedded"]), json.loads(live))
    except ValueError: return False

for case in v["cases"]:
    pin = {"embedded": v["embeddedSha256"], "other": v["otherSha256"]}.get(case["pin"], case["pin"])
    admitted = True if (pin and digest(v["embedded"]) == pin) else compatible(case["live"])
    if admitted != case["admitted"]:
        raise SystemExit("oracle disagrees: " + case["name"])
print("ok")
