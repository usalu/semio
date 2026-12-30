"""🔎 Verify native GAEB profile registrations and edited output independently."""

import json
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET


composition = Path("🌎️hub/🧩️compositions/📑️tender")
fixture = json.loads((composition / "🧪️tests/gaeb-native.json").read_bytes())
descriptor = json.loads((composition / "🧩️component/🔣️.json").read_bytes())
apps = {app["id"]: app for app in descriptor["manifest"]["apps"]}
assert len([app for app in apps.values() if app["dialect"]["artifactKind"] == fixture["artifactKind"]]) == len(fixture["profiles"])
for profile in fixture["profiles"]:
    app = apps[profile["app"]]
    assert app["role"] == "editor"
    assert app["dialect"]["subset"] == profile["subset"]
    assert app["label"]["native"] == {"en": profile["label"], "de": profile["label"]}
    assert app["io"]["artifactSchema"] == "tender.tendering"
    assert {"framework.window.table", "tender.preview"} <= {window["bodyKey"] for window in app["windowKinds"]}
    commands = {command["id"]: command for command in app["commands"]}
    for action in ("openArtifactFile", "saveArtifactFile"):
        args = {arg["id"]: arg["default"] for arg in commands[action]["args"]}
        assert args == {"extension": profile["extension"], "formatKind": fixture["artifactKind"], "mediaType": fixture["mediaType"], "binary": False}
print("Verified native GAEB application registrations and command arguments.")

if len(sys.argv) > 1:
    output, schemas = map(Path, sys.argv[1:])
    exchange = Path("✏️s/🔌️plugins/📑️tender/🗿️artifacts/🧪️exchange")
    base = json.loads((exchange / fixture["base"]).read_bytes())
    positions = [row for row in base["items"] if row["kind"] == "item"]
    prices = [row["price"] for row in positions]
    prices[0] = fixture["editedPrice"]
    for profile in fixture["profiles"]:
        phase = profile["phase"]
        namespace = f"http://www.gaeb.de/GAEB_DA_XML/DA{phase}/3.4"
        path = output / f"edited{profile['extension']}"
        root = ET.parse(path).getroot()
        assert root.tag == f"{{{namespace}}}GAEB"
        assert [node.text for node in root.iter(f"{{{namespace}}}DP")] == [phase]
        if phase == "83":
            quantities = [profile["editedQuantity"], *(row["quantity"] for row in positions[1:])]
            assert [float(node.text) for node in root.iter(f"{{{namespace}}}Qty")] == quantities
            assert {node.tag.rsplit("}", 1)[-1] for node in root.iter()}.isdisjoint({"UP", "IT", "Totals", "VAT"})
        else:
            assert [float(node.text) for node in root.iter(f"{{{namespace}}}UP")] == prices
        schema, = schemas.glob(f"GAEB_DA_XML_{phase}_3.4_*.xsd")
        subprocess.run(["xmllint", "--nonet", "--noout", "--schema", str(schema), str(path)], check=True)
    print("Verified phase namespace, quantities, pricing and publisher schemas after native edits.")

cases = json.loads(Path("✏️s/🔌️plugins/📑️tender/🧪️tests/native-bid.json").read_bytes())
editors = [app for app in apps.values() if app["role"] == "editor"]
assert len(editors) == 12
for editor in editors:
    commands = {cmd["id"]: cmd for cmd in editor["commands"]}
    args = lambda name: {arg["id"]: arg["default"] for arg in commands[name]["args"]}
    natural = args("openArtifactFile")
    assert natural == args("saveArtifactFile")
    if natural["extension"] == ".sia.zip":
        spec = json.loads((composition / "🧪️tests/sia-set-native.json").read_bytes())
        assert editor["id"] == spec["app"] and natural["binary"] is True
        assert natural["mediaType"] == spec["mediaType"] and natural["formatKind"] == spec["artifactKind"]
    swiss = cases["swiss"]
    for key in ("review", "apply", "invite", "submit"):
        command = commands[swiss[key]]
        assert all(command["label"]["native"][lang] for lang in ("en", "de"))
        if key in ("review", "apply"):
            assert args(swiss[key])["fileAccept"] == swiss["accept"]
            assert args(swiss[key])["fileMaximumBytes"] == 2097152
        else:
            assert [v["value"] for v in command["args"][0]["schema"]["options"]] == [f["id"] for f in swiss["formats"]]
    order = commands["exportGaebOrder"]
    assert {arg["id"] for arg in order["args"]} == {"fileDate", "date", "number", *(party + key for party in ("owner", "contractor") for key in ("Name", "Street", "PostalCode", "City"))}
    outbound = args("exportMediaFile")
    assert outbound["filename"] == "tender" + natural["extension"]
    assert outbound["mediaType"] == natural["mediaType"] and outbound["formatKind"] == natural["formatKind"]
    assert outbound["outputPort"] == "artifact:native"
    port, = [port for port in editor["io"]["ports"] if port["id"] == outbound["outputPort"]]
    assert port["direction"] == "out" and port["kindId"] == natural["formatKind"]
    for case in cases["profiles"]:
        for job in ("review", "apply"):
            cmd = commands[case[job]]
            assert all(cmd["label"]["native"][lang] for lang in ("en", "de"))
            defaults = {arg["id"]: arg["default"] for arg in cmd["args"]}
            assert defaults["fileAccept"] == case["extension"]
            assert defaults["fileMaximumBytes"] == 2097152
        args = {arg["id"] for arg in commands[case["submit"]]["args"]}
        assert {"date", *cases["bidder"]} <= args
        assert ("number" in args) == (case["extension"] == ".onlv")
    for phase in ("85", "86", "87"):
        case = next(row for row in fixture["profiles"] if row["phase"] == phase)
        assert all("X" + phase in commands[case["export"]]["label"]["native"][lang] for lang in ("en", "de"))
    assert len(commands["exportTenderCopy"]["args"][0]["schema"]["options"]) == 10
print("Verified review, apply, bid download and copy contracts in twelve native editors.")

bridge = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save")
for suffix, name, accepted in json.loads((bridge / "extensions.json").read_bytes()):
    extension = "." + suffix
    stem = name[:-len(extension)]
    assert bool(stem and name.lower().endswith(extension)) == accepted, name
print("Verified filename fixtures with Python string matching.")
