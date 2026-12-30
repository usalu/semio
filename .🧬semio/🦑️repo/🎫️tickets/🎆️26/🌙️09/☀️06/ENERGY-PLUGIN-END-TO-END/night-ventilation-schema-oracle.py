"""🔬 Validate the candidate ventilation object against the official local EnergyPlus schema."""
from pathlib import Path
import json
import sys
import jsonschema

ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / "night-ventilation-contract.json").read_text())
schema = json.loads(Path(sys.argv[1]).read_text())
object_schema = schema["properties"]["ZoneVentilation:DesignFlowRate"]
document = fixture["epjson"]["ZoneVentilation:DesignFlowRate"]
jsonschema.Draft7Validator(object_schema).validate(document)
item = next(iter(document.values()))
model = fixture["model"]
assert item["design_flow_rate_calculation_method"] == "Flow/Zone"
assert item["design_flow_rate"] == model["design_flow_m3_s"]
assert item["fan_pressure_rise"] == model["fan_delta_pressure_pa"] == 0
assert [item["constant_term_coefficient"], item["temperature_term_coefficient"], item["velocity_term_coefficient"], item["velocity_squared_term_coefficient"]] == [1, 0, 0, 0]
assert model["hourly_schedule"] == [1] * 7 + [0] * 11 + [1] * 6
assert model["independent_infiltration_ach"] == 0.5
invalid = {"bad": dict(item, design_flow_rate=-1)}
assert list(jsonschema.Draft7Validator(object_schema).iter_errors(invalid))
print("Candidate object passes EnergyPlus schema; negative flow rejected. References, runtime semantics and encoder are untested.")
