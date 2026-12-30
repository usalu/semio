import { expect, test } from "bun:test";
import { divide, multiply, subtract } from "mathjs";
import model from "../../../🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json";
import fixture from "./🔣️.json";

test("editing a terminal preserves the loop's weighted design flow", () => {
    const loop = model.model.air_loops.find(({id}) => id === Number(fixture.target))!;
    const design = model.model.air_system_designs.find(({air_loop_id}) => air_loop_id === loop.id)!;
    const multipliers = design.terminals.map(({zone_id}) => model.model.zones.find(({id}) => id === zone_id)!.multiplier);
    const requested = Number(fixture.flow);
    const other = Number(divide(subtract(loop.design_supply_air_flow_m3_s, multiply(requested, multipliers[0]!)), multipliers[1]!));
    expect([requested, other]).toEqual(fixture.expectedFlows);
    expect(Number(subtract(loop.design_supply_air_flow_m3_s, multiply(Number(fixture.excessFlow), multipliers[0]!)))).toBeLessThan(0);
    expect(design.fan_pressure_pa).not.toBe(Number(fixture.pressure));
});
