"""🌬️ Independent central-air authoring and reversal laws."""

import copy
import math
import struct

from mutate_energy_model_1_mutation_vocabulary import applied, no_op, rejected, unchanged

KIND = "configure-air-system"
VECTOR_ROOTS = {
    "configure-air-system-installs-design": "shared://🧬️mutations/🎛️air-system-design/🛠️configure/✅️installs",
    "configure-air-system-refuses-absent-loop": "shared://🧬️mutations/🎛️air-system-design/🛠️configure/⛔️refuses",
}


def _positive(value):
    return math.isfinite(value) and value > 0


def _heating(coil):
    if coil is None:
        return True
    efficiency = coil["efficiency"]
    return _positive(coil["capacity_w"]) and _positive(efficiency) and (
        efficiency >= 1 if coil["source"] == "HeatPump" else efficiency <= 1
    )


def _valid(model, row, loop):
    if row["air_loop_id"] != loop["id"]:
        return False
    schedules = {entry["id"] for family in model["schedules"].values() for entry in family}
    if row["availability_schedule_id"] not in schedules:
        return False
    manager = next((entry for entry in model["setpoint_managers"] if entry["id"] == row["setpoint_manager_id"]), None)
    if manager is None or (manager["kind"] == "Scheduled" and manager["schedule_id"] not in schedules):
        return False
    kind = manager["kind"]
    if isinstance(kind, dict) and "OutdoorAirReset" in kind:
        reset = kind["OutdoorAirReset"]
        if not all(map(math.isfinite, reset.values())) or reset["low_outdoor_c"] >= reset["high_outdoor_c"]:
            return False
    low, high = row["minimum_supply_temperature_c"], row["maximum_supply_temperature_c"]
    pressure, efficiency = row["fan_pressure_pa"], row["fan_efficiency"]
    if not (math.isfinite(low) and math.isfinite(high) and low <= high
            and math.isfinite(pressure) and pressure >= 0 and 0 < efficiency <= 1 and _heating(row.get("heating"))):
        return False
    cooling = row.get("cooling")
    if cooling is not None and not (_positive(cooling["capacity_w"]) and _positive(cooling["cop"]) and 0 < cooling["sensible_heat_ratio"] <= 1):
        return False
    zones = {entry["id"]: entry["multiplier"] for entry in model["zones"]}
    terminals = row["terminals"]
    ids = {terminal["zone_id"] for terminal in terminals}
    if len(ids) != len(terminals) or len(ids) != len(loop["terminal_zone_ids"]) or ids != set(loop["terminal_zone_ids"]):
        return False
    if not all(terminal["zone_id"] in zones and zones[terminal["zone_id"]] > 0
               and _positive(terminal["supply_flow_m3_s"]) and _heating(terminal.get("reheat")) for terminal in terminals):
        return False
    flow = loop["design_supply_air_flow_m3_s"]
    supplied = math.fsum(terminal["supply_flow_m3_s"] * zones[terminal["zone_id"]] for terminal in terminals)
    if not _positive(flow) or abs(flow - supplied) > 1e-6 * flow:
        return False
    outdoor = [entry for entry in model["outdoor_air_systems"] if entry["air_loop_id"] == loop["id"]]
    recovery, economizer = row.get("heat_recovery_effectiveness"), row.get("economizer")
    if isinstance(economizer, dict) and "FixedDryBulb" in economizer:
        if not math.isfinite(economizer["FixedDryBulb"]["lockout_c"]):
            return False
    return (
        len(outdoor) <= 1
        and all(0 <= entry["min_oa_flow_m3_s"] <= flow for entry in outdoor)
        and (economizer is not None) == any(entry["economizer_enabled"] for entry in outdoor)
        and (recovery is None or (bool(outdoor) and 0 < recovery <= 0.95))
    )


def _words(value):
    if isinstance(value, dict):
        return {key: _words(word) for key, word in value.items()}
    if isinstance(value, list):
        return [_words(word) for word in value]
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        return struct.pack(">d", value)
    return value


def configure(before, payload):
    """📝️ Applies a whole design, preserving the existing row rank."""
    model = before["model"]
    target = payload["airLoopId"]
    path = [str(target)]
    loop = next((entry for entry in model["air_loops"] if entry["id"] == target), None)
    if loop is None:
        return unchanged(before), rejected("mutation.target-missing", path)
    rows = model["air_system_designs"]
    previous = [(index, row) for index, row in enumerate(rows) if row["air_loop_id"] == target]
    proposed = payload.get("design")
    others = {row["id"] for row in rows if row["air_loop_id"] != target}
    if len(previous) > 1 or any(row["id"] in others for _, row in previous) or (proposed is not None and proposed["id"] in others):
        return unchanged(before), rejected("mutation.duplicate-id", path)
    original = previous[0][1] if previous else None
    if any(row is not None and not _valid(model, row, loop) for row in (original, proposed)):
        return unchanged(before), rejected("mutation.invariant", path)
    if _words(original) == _words(proposed):
        return unchanged(before), no_op()
    position = previous[0][0] if previous else payload.get("index")
    position = len(rows) if position is None else position
    if position > len(rows):
        return unchanged(before), rejected("mutation.target-missing", path)
    after = unchanged(before)
    updated = after["model"]["air_system_designs"]
    updated[position:position + bool(previous)] = [] if proposed is None else [copy.deepcopy(proposed)]
    return after, applied()


def invert(before, payload):
    """↩️ Restores the full previous design at its original rank."""
    _, outcome = configure(before, payload)
    if outcome["status"] != "applied":
        return []
    target = payload["airLoopId"]
    position, previous = next(((index, row) for index, row in enumerate(before["model"]["air_system_designs"])
                               if row["air_loop_id"] == target), (None, None))
    return [(KIND, {"airLoopId": target, "design": copy.deepcopy(previous), "index": position})]


VOCABULARY = {KIND: configure}
EXTRA_INVERT = {KIND: invert}
