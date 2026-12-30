from pathlib import Path
import math
import sys
ticket = Path(__file__).parent
sys.path.insert(0, str(ticket / '🗑️generated/ifc-cube-oracle-lib'))
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.shape
source = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/slab-openings.ifc')
file = ifcopenshell.open(str(source))
shape = ifcopenshell.geom.create_shape(ifcopenshell.geom.settings(), file.by_id(303))
radius = 5.2
angle = 2 * math.asin(2 / radius)
area_segment = radius * radius * (angle - math.sin(angle)) / 2
ideal = (4 + 2 * area_segment) * 0.2 - 0.025 - math.pi * 0.05**2 * 0.2
print({'engine': ifcopenshell.version, 'vertices': len(shape.geometry.verts)//3, 'triangles': len(shape.geometry.faces)//3, 'volume': ifcopenshell.util.shape.get_volume(shape.geometry), 'analytic': ideal, 'transform': shape.transformation.matrix})
