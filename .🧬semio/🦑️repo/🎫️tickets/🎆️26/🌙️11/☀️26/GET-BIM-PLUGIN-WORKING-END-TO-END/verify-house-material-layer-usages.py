"""🧱 Verify captured wall, slab and ceiling material usage relationships."""
from pathlib import Path
import ifcopenshell

capture = Path(__file__).parent / "🗑️generated/acceptance-1796802184244-64b136ad/previous-Family-House.ifc"
model = ifcopenshell.open(str(capture))
wall = [503,529,553,572,611,623,635,647,659,675,685,706,722,732,742,752,762,776,792,802,816,826,847,863,873,883,893,903,913,923]
slab = [1881,1904,1930,1956]
ceiling = [2022,2036,2046,2053]
for start, products, expected_class, axis in [(4189,wall,"IfcWall","AXIS2"),(4219,slab,"IfcSlab","AXIS3"),(4223,ceiling,"IfcCovering","AXIS3")]:
    for ordinal, product_id in enumerate(products):
        row = model.by_id(start + ordinal)
        assert row.is_a("IfcRelAssociatesMaterial")
        assert [x.id() for x in row.RelatedObjects] == [product_id]
        assert row.RelatedObjects[0].is_a() == expected_class
        usage = row.RelatingMaterial
        assert usage.is_a("IfcMaterialLayerSetUsage")
        assert usage.id() == product_id + 1
        assert usage.LayerSetDirection == axis and usage.DirectionSense == "NEGATIVE"
        assert usage.ForLayerSet.is_a("IfcMaterialLayerSet")
print("PASS: 30 wall, 4 slab and 4 ceiling source material usages")
