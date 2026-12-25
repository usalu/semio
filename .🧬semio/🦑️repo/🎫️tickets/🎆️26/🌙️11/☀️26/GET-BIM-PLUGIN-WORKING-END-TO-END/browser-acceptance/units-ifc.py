"""📐️ The same house in metres, millimetres and feet, and one moved to a site at 2,600,000 / 1,200,000 m: python3 -I units-ifc.py <metre house.ifc> <out directory>. Needs ifcopenshell."""
import os, sys
import ifcopenshell, ifcopenshell.util.unit

source, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
for name, unit in (("metre", "METRE"), ("millimetre", "MILLIMETRE"), ("foot", "FOOT")):
    ifcopenshell.util.unit.convert_file_length_units(ifcopenshell.open(source), unit).write(os.path.join(out, f"house-{name}.ifc"))
far = ifcopenshell.open(source)
scale = ifcopenshell.util.unit.calculate_unit_scale(far)
for site in far.by_type("IfcSite"):
    point = site.ObjectPlacement.RelativePlacement.Location
    x, y, z = point.Coordinates
    point.Coordinates = (x + 2600000 / scale, y + 1200000 / scale, z)
far.write(os.path.join(out, "house-far-site.ifc"))
print(sorted(os.listdir(out)))
