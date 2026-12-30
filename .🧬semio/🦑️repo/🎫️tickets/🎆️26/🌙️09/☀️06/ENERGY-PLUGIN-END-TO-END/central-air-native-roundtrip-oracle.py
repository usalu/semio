"""🔎 Independently inspect a future native round-trip export or test the oracle with a neutral graph."""
import copy
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).parent
def load(name, file):
    spec = importlib.util.spec_from_file_location(name, HERE / file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

raw = load("raw", "central-air-raw-admission.py")
inverse = load("inverse", "central-air-export-inverse.py")
fixture = json.loads((HERE / "central-air-export-inverse.fixture.json").read_text())
expected = fixture["model"]
fields = ("loop_id", "design_id", "manager_id", "zone_id", "supply_node_id", "return_node_id", "availability_id", "setpoint_id", "flow_m3_s", "fan_pressure_pa", "fan_efficiency", "heating_capacity_w", "heating_efficiency", "minimum_c", "maximum_c", "setpoint_c")

def check(doc):
    candidate, owners = raw.prepare(doc)
    if len(owners) != 17:
        raise ValueError("wrong number of owned graph records")
    for field in fields:
        if candidate[field] != expected[field]:
            raise ValueError(f"{field}: {candidate[field]} != {expected[field]}")
    if candidate["always_id"] != 13:
        raise ValueError("incorrect always-on schedule identity")
    return candidate

if sys.argv[1:] == ["--self-test"]:
    document, _ = inverse.graph(expected)
    check(document)
    changes = [
        lambda d: d["Branch"]["Central Main Branch"]["components"].reverse(),
        lambda d: d["Fan:ConstantVolume"]["Central Fan"].update(pressure_rise=301),
        lambda d: d["Coil:Heating:Electric"]["Central Heater"].update(nominal_capacity=99999),
        lambda d: d["ZoneHVAC:AirDistributionUnit"]["Central ADU"].update(air_terminal_name="missing"),
        lambda d: d["AvailabilityManager:Scheduled"]["Central Availability"].update(schedule_name="Schedule 12"),
    ]
    for change in changes:
        altered = copy.deepcopy(document)
        change(altered)
        try:
            check(altered)
        except (ValueError, KeyError, TypeError):
            continue
        raise AssertionError("oracle accepted altered graph")
    print("PASS independent graph reference and five changed topologies/parameters")
elif len(sys.argv) == 2:
    check(json.loads(Path(sys.argv[1]).read_text()))
    print("PASS emitted epJSON graph, references, native mapping and physical inputs")
else:
    raise SystemExit("usage: central-air-native-roundtrip-oracle.py --self-test | <native-epJSON>")
