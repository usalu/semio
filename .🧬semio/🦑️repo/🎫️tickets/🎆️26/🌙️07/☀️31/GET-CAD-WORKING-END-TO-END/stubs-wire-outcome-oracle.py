"""Writes the outcome table into the Python reference, the feature outline and the oracle manifest from the generator's summary."""
import json
import pathlib

T = pathlib.Path("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END")
SUBSET = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any")
summary = json.loads((T / "🗑️generated/stubs-outcome-scenarios.json").read_text(encoding="utf8"))
KIND_ORDER = ["create-shape-model", "delete-shape-model", "create-building-model", "delete-building-model", "create-energy-model", "delete-energy-model", "create-structure-classic-model", "delete-structure-classic-model", "create-drawing", "delete-drawing", "create-brep", "delete-brep", "create-node", "delete-node", "rename-node", "change-reference-hidden", "change-reference-locked", "change-reference-width", "move-reference", "replace-reference-media", "replace-references"]
rows = sorted(summary["outcomes"], key=lambda row: (KIND_ORDER.index(row["kind"]), row["status"]))

py = SUBSET / "🧪️tests/📐️mutate-cad-1/🐍️.py"
text = py.read_text(encoding="utf8")
table = "\n    ".join('("%s", "%s"),' % (row["kind"], row["status"]) for row in rows)
if "@@OUTCOMES@@" in text:
    text = text.replace("@@OUTCOMES@@", table)
    py.write_text(text, encoding="utf8")

feature = SUBSET / "🧪️tests/📐️mutate-cad-1/🥒️.feature"
f = feature.read_text(encoding="utf8")
brep_rows = {
    "create-brep": "🧊️create-brep/🧊️inserts-topology-at-middle",
    "delete-brep": "🧹delete-brep/🧹️removes-middle-topology",
}
for kind, vector in brep_rows.items():
    if "| " + kind + " " in f:
        continue
    anchor_kind = "delete-drawing"
    lines = f.split("\n")
    out = []
    for line in lines:
        out.append(line)
        if line.strip().startswith("| " + anchor_kind + " ") and kind == "create-brep":
            out.append("      | %-30s | %s |" % ("create-brep", vector))
        if line.strip().startswith("| " + anchor_kind + " ") and kind == "delete-brep":
            out.append("      | %-30s | %s |" % ("delete-brep", vector))
    f = "\n".join(out)

outline = ["", "  @id-outcome", "  @level-exhaustive", "  @mode-differential", "  Scenario Outline: The committed <kind> vector declares the <status> outcome and leaves the document exactly as it was", "    Given the committed specification vector for the <kind> kind and its <status> outcome", "      \"\"\"", "      {", "        \"kind\": \"<kind>\",", "        \"status\": \"<status>\",", "        \"before\": \"shared://🧬️mutations/<vector>/📸️snapshot/⬅️before/🔣️.json\",", "        \"mutation\": \"shared://🧬️mutations/<vector>/🦠️mutation/🔣️.json\",", "        \"outcome\": \"shared://🧬️mutations/<vector>/🎯️outcome/🔣️.json\",", "        \"after\": \"shared://🧬️mutations/<vector>/📸️snapshot/➡️after/🔣️.json\"", "      }", "      \"\"\"", "    Then the committed mutation payload declares the <kind> kind", "    And the committed outcome declares the <status> status, with its code and path when it is a refusal", "    And the after-snapshot equals the before-snapshot", "    Examples:", "      | id | kind | status | vector |"]
for row in rows:
    outline.append("      | %s-%s | %s | %s | %s/%s |" % (row["kind"], row["status"], row["kind"], row["status"], row["directory"], row["scenarioDirectory"]))
marker = "  @id-identity-round-trip"
if "@id-outcome" not in f:
    f = f.replace(marker, "\n".join(outline).lstrip("\n") + "\n\n" + marker, 1)
feature.write_text(f, encoding="utf8")

manifest = SUBSET / "🔮️oracles/🔣️.json"
m = json.loads(manifest.read_text(encoding="utf8"))
catalog = m["mutationCatalogs"][0]
vectors = {v["mutationId"]: v for v in catalog["vectors"]}
for kind, info in summary["applied"].items():
    vectors.setdefault(kind, {"mutationId": kind, "sourceMutationDirectoryName": info["directory"], "mutationDirectoryName": info["directory"], "scenarios": [{"id": "inserts-topology-at-middle" if kind == "create-brep" else "removes-middle-topology", "directoryName": info["scenarioDirectory"]}]})
for row in rows:
    vector = vectors[row["kind"]]
    if not any(s["directoryName"] == row["scenarioDirectory"] for s in vector["scenarios"]):
        vector["scenarios"].append({"id": row["scenarioId"], "directoryName": row["scenarioDirectory"]})
catalog["vectors"] = sorted(vectors.values(), key=lambda v: v["mutationId"])
manifests = m["mutationManifests"][0]["mutations"]
known = {entry["id"] for entry in manifests}
for kind, variant in [("create-brep", "CreateBrep"), ("delete-brep", "DeleteBrep")]:
    if kind not in known:
        manifests.append({"id": kind, "capability": "cad-1-mutate", "payloadSchema": "🧬️.schema.json", "outcomes": ["applied", "rejected"], "productionDispatch": {"operation": kind, "bridgeVersion": 1, "variant": variant}, "oracleRequirements": [{"capability": "cad-1-mutate", "qualifyingKind": "verified-native-second-implementation"}], "subset": "brep"})
m["mutationManifests"][0]["mutations"] = sorted(manifests, key=lambda entry: entry["id"])
declared = {}
for row in rows:
    declared.setdefault(row["kind"], set()).add(row["status"])
problems = []
for entry in m["mutationManifests"][0]["mutations"]:
    for status in ("no-op", "rejected"):
        if status in entry["outcomes"] and status not in declared.get(entry["id"], set()):
            problems.append((entry["id"], status))
print("declared outcomes still without a vector:", problems)
manifest.write_text(json.dumps(m, ensure_ascii=False, indent=2) + "\n", encoding="utf8")
