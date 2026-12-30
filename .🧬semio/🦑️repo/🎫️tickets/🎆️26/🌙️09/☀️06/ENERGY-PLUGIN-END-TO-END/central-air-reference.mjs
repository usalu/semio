import assert from 'node:assert/strict';

export function verifyWinterReference(step, library) {
  const math = library.create(library.all, { number: 'BigNumber', precision: 40 });
  const design = step.design;
  const input = step.input;
  const flow = math.sum(input.zones.map((zone, i) => math.multiply(design.terminals[i].supply_flow_m3_s, zone.multiplier)));
  const returnTemperature = math.divide(math.sum(input.zones.map((zone, i) => math.multiply(design.terminals[i].supply_flow_m3_s, zone.multiplier, zone.temperature_c))), flow);
  const outdoorFraction = math.divide(input.minimum_outdoor_flow_m3_s, flow);
  const recoveredTemperature = math.add(input.outdoor_temperature_c, math.multiply(design.heat_recovery_effectiveness, math.subtract(returnTemperature, input.outdoor_temperature_c)));
  const mixedTemperature = math.add(returnTemperature, math.multiply(outdoorFraction, math.subtract(recoveredTemperature, returnTemperature)));
  const capacityRate = math.multiply(flow, 1.2, 1006);
  const fan = math.divide(math.multiply(flow, design.fan_pressure_pa), design.fan_efficiency);
  const recovery = math.multiply(outdoorFraction, capacityRate, math.subtract(recoveredTemperature, input.outdoor_temperature_c));
  const heat = math.subtract(math.multiply(capacityRate, math.subtract(input.scheduled_setpoint_c, mixedTemperature)), fan);
  const expected = step.expected;
  const near = (actual, value) => assert.ok(Math.abs(math.number(actual) - value) <= 1e-8, String(actual) + ' != ' + value);
  near(mixedTemperature, expected.mixed_air_temperature_c);
  near(outdoorFraction, expected.outdoor_air_fraction);
  near(fan, expected.purchases.fan_w);
  near(recovery, expected.heat_recovery_w);
  near(heat, expected.heating_coil_w);
  near(math.divide(heat, design.heating.efficiency), expected.purchases.heating_gas_w);
  design.terminals.forEach((terminal, i) => {
    const massFlow = math.multiply(terminal.supply_flow_m3_s, 1.2);
    const conductance = math.multiply(massFlow, 1006);
    near(massFlow, expected.zones[i].mass_flow_kg_s);
    near(conductance, expected.zones[i].conductance_w_k);
    near(math.multiply(conductance, input.scheduled_setpoint_c), expected.zones[i].source_w);
  });
}
