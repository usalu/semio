import base64, importlib.util, json, sys
from pathlib import Path

sys.dont_write_bytecode=True
folder=Path(__file__).parent
spec=importlib.util.spec_from_file_location("gis_probe",folder/"gis-isolated-probe.py")
probe=importlib.util.module_from_spec(spec); spec.loader.exec_module(probe)
fixture=json.loads((folder/"gis-semantic-history-vectors.json").read_text())
for row in fixture["vectors"]:
    body=json.dumps({"positions":row["positions"],"routes":[],"regions":[]}).encode()
    result={"artifactId":"map","format":"map:out","contentBytes":len(body),"untrusted":{"content":{"contentBase64":base64.b64encode(body).decode()}}}
    try:
        evidence=probe.map_semantic(result,"map",fixture["label"],row["count"],tuple(fixture["coordinates"]) if row["present"] else None)
        actual=True
    except (ValueError, KeyError): actual=False
    assert actual==row["valid"], row["name"]
print(f'Python semantic vectors: {len(fixture["vectors"])} passed')

for case in fixture["inferenceDiscovery"]:
    try:
        actual=probe.inference_declaration(case["listing"],case["kind"])
    except ValueError:
        actual="refused"
    assert actual==case["expected"], case["name"]
print(f'Python inference discovery vectors: {len(fixture["inferenceDiscovery"])} passed')
