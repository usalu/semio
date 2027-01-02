from pathlib import Path
import json, sqlite3
fixture = json.loads((Path(__file__).parent / "infiltration-design-flow-contract.fixture.json").read_text())
db = sqlite3.connect(":memory:")
for case in fixture["cases"]:
    g = case["geometry"]
    scale = {"Flow/Zone":1,"Flow/Area":g["floorAreaM2"],"Flow/ExteriorArea":g["exteriorAreaM2"],"Flow/ExteriorWallArea":g["exteriorWallAreaM2"],"AirChanges/Hour":g["volumeM3"]/3600}[case["method"]]
    a,b,c,d = case["coefficients"]
    base, flow = db.execute("select ? * ?, ? * ? * ? * (? + ? * ? + ? * ? + ? * ? * ?)", (case["magnitude"],scale,case["magnitude"],scale,case["schedule"],a,b,case["deltaT"],c,case["windMps"],d,case["windMps"],case["windMps"])).fetchone()
    assert abs(base-case["expectedBaseM3s"]) < 1e-12 and abs(flow-case["expectedFlowM3s"]) < 1e-12
    print(case["method"], base, flow)
