"""🏗️ IfcOpenShell reads the CAD IFC export: `check-exports-ifc.py DIRECTORY` (holds check.ifc, written by the cad-io test)."""
import math
import sys

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.element
import ifcopenshell.util.unit
import numpy

model = ifcopenshell.open(sys.argv[1] + "/check.ifc")
settings = ifcopenshell.geom.settings()
failures = []


def expect(label, ok, seen):
    print(("ok  " if ok else "FAIL"), label, seen)
    ok or failures.append(label)


expect("schema IFC4", model.schema == "IFC4", model.schema)
expect("unit is the metre", ifcopenshell.util.unit.calculate_unit_scale(model) == 1.0, ifcopenshell.util.unit.calculate_unit_scale(model))
proxies = model.by_type("IfcBuildingElementProxy")
expect("two proxies", len(proxies) == 2, len(proxies))
wanted = [((2.0, 3.0, 4.0), 24.0, 1e-6, (0x33, 0x66, 0x99), "Walls"), ((2.0, 2.0, 2.0), 2 * math.pi, 0.15, (0xCC, 0x33, 0x33), "Posts")]
for proxy, (extent, volume, relative, colour, layer) in zip(proxies, wanted):
    shape = ifcopenshell.geom.create_shape(settings, proxy)
    points = numpy.array(shape.geometry.verts).reshape(-1, 3)
    faces = numpy.array(shape.geometry.faces).reshape(-1, 3)
    size = points.max(axis=0) - points.min(axis=0)
    signed = sum(numpy.dot(points[a], numpy.cross(points[b], points[c])) for a, b, c in faces) / 6
    expect(f"{layer} extent {extent} m", numpy.allclose(size, extent, atol=0.1), size.round(4).tolist())
    expect(f"{layer} outward volume {volume:.4f}", abs(signed - volume) <= relative * volume, round(float(signed), 4))
    representation = proxy.Representation.Representations[0]
    layers = [assignment.Name for assignment in model.by_type("IfcPresentationLayerAssignment") if representation in assignment.AssignedItems or set(representation.Items) & set(assignment.AssignedItems)]
    expect(f"layer {layer}", layers == [layer], layers)
    styled = [style for item in representation.Items for styled in model.get_inverse(item) if styled.is_a("IfcStyledItem") for style in model.traverse(styled) if style.is_a("IfcColourRgb")]
    seen = tuple(round(value * 255) for value in (styled[0].Red, styled[0].Green, styled[0].Blue)) if styled else None
    expect(f"{layer} colour {colour}", seen == colour, seen)
if proxies:
    box = ifcopenshell.geom.create_shape(settings, proxies[0])
    expect("12 triangles on the box", len(box.geometry.faces) == 36, len(box.geometry.faces) // 3)
sys.exit(1 if failures else 0)
