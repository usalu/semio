import { describe, expect, it } from "vitest";
import { BufferGeometry, InstancedMesh, MeshBasicMaterial } from "@semio-tech/ui-react";
import fixture from "./🔣️.json";
import { worldInstancedOverlay } from "../🟦️.ts";

describe("instance wire overlay", () => {
  it("shares the native instance buffer and follows progressive draw count", () => {
    const source = new InstancedMesh(new BufferGeometry(), new MeshBasicMaterial(), fixture.capacity);
    source.count = fixture.initial;
    const wire = worldInstancedOverlay(source, new MeshBasicMaterial());
    expect(wire.geometry).toBe(source.geometry);
    expect(wire.instanceMatrix).toBe(source.instanceMatrix);
    expect(wire.count).toBe(fixture.initial);
    source.count = fixture.next;
    wire.onBeforeRender(null as never, null as never, null as never, null as never, null as never, null as never);
    expect(wire.count).toBe(fixture.next);
  });
});
