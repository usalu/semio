import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
import { Box3, Mesh, SphereGeometry } from "three";
import wiring from "../🧫️fixtures/🎚️sliders.json";
import { assertExpectedBoundingBox, assertExpectedPerimeter, assertExpectedVolume, assertFixtureContract, assertOpChainDeclared, loadExample, simpson, sliders } from "../../../🧪️tests/🧩️geometry/🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const { dsl, fixture } = loadExample(here, "🍩️sphere-cut-with-torus", "sphere-cut-with-torus");
const knob = sliders(dsl);

describe("sphere-cut-with-torus", () => {
  it("ships primary asset", () => {
    expect(dsl.length).toBeGreaterThan(8);
  });

  it("commits a well-formed expected-geometry fixture", () => {
    assertFixtureContract(fixture, "sphere-cut-with-torus");
  });

  it("labels every slider after the port it drives", () => {
    for (const slider of wiring.sliders) {
      expect(dsl).toContain(`input-slider id="${slider.id}" label="${slider.label}"`);
      expect([...dsl.matchAll(new RegExp(`${slider.id}@number->(\\S+)`, "g"))].map((match) => match[1])).toEqual([slider.drives]);
    }
    const reach = new Box3().setFromObject(new Mesh(new SphereGeometry(knob.slider_2, 64, 64)));
    expect(reach.max.z).toBeCloseTo(fixture.expect.boundingBoxMax![2], 6);
    expect(reach.min.z).toBeCloseTo(fixture.expect.boundingBoxMin![2], 6);
  });

  it("declares exactly the op chain its dsl wires", () => {
    assertOpChainDeclared(dsl, fixture);
  });

  it("recomputes the committed difference volume by its own quadrature", () => {
    const ball = knob.slider_2;
    const major = 2.0;
    const minor = 0.5;
    const shell = (angle: number) => {
      const cosine = Math.cos(angle);
      const discriminant = major * major * cosine * cosine - major * major + ball * ball;
      if (discriminant <= 0) return 0;
      const reach = Math.min(minor, Math.max(0, -major * cosine + Math.sqrt(discriminant)));
      return 2 * Math.PI * ((major * reach * reach) / 2 + (cosine * reach ** 3) / 3);
    };
    const inside = simpson(shell, 0, 2 * Math.PI, 16000);
    assertExpectedVolume(fixture, (4 / 3) * Math.PI * ball ** 3 - inside);
    const reachRadius = (ball * ball + major * major - minor * minor) / (2 * major);
    assertExpectedBoundingBox(fixture, [-reachRadius, -reachRadius, -ball], [reachRadius, reachRadius, ball]);
    expect(fixture.expect.kernelVolumeNode).toBe("brep_measure_volume_2");
    expect(fixture.expect.kernelVolumeTolerance).toBeLessThanOrEqual(1e-5);
    expect(fixture.kernelStatus).toBe("green");
  });
});
