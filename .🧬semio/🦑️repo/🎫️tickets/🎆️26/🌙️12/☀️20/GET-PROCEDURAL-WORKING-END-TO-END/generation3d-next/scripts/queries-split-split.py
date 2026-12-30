import os,re
Q='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries'
L=Q+'/📍️location'
M=Q+'/📏mass-properties'
LC='semio_framework_3d_brep_queries_location'
def read(p): return open(p,encoding='utf-8').read()
def write(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    open(p,'w',encoding='utf-8',newline='').write(s)
def sub(s,old,new):
    assert s.count(old)==1,(old,s.count(old))
    return s.replace(old,new)
def move(a,b):
    assert os.path.exists(a) and not os.path.exists(b),(a,b)
    os.makedirs(os.path.dirname(b),exist_ok=True)
    os.rename(a,b)

assert not os.path.exists(L)
root=read(M+'/🦀️.rs')
face=read(M+'/📍️face-edge-and-solid-distance/🦀️.rs')
loops=read(M+'/🔁️loop-areas-and-volume-moments/🦀️.rs')

a=face.index("/// 📏 Closest point on `solid` to `point`")
b=face.index("// #endregion 🔖️Distance",a)
on_solid=face[a:b]; face=face[:a].rstrip()+"\n"+face[b:]
face=sub(face,"the exact solid to solid distance and overlap tests and the closest point on a solid.","and the exact solid to solid distance and overlap tests.")

a=loops.index("pub(super) fn face_surface(")
a=loops.rindex("// 🚫️async",0,a)
b=loops.index("\n}\n",a)+3
surface_fn=loops[a:b]; loops=loops[:a]+loops[b:].lstrip("\n")

a=root.index("// #region 🔖️Oracle\n"); end="// #endregion 🔖️Oracle\n"; b=root.index(end)+len(end)
block=root[a:b]; root=root[:a]+root[b:].lstrip("\n")
body=block[block.index("pub mod oracle {\n")+len("pub mod oracle {\n"):block.rindex("\n}\n// #endregion 🔖️Oracle")]
body="\n".join(l[4:] if l.startswith("    ") else l for l in body.split("\n"))+"\n"
body=sub(body,"algorithms (WFC-crate","algorithms (WFC-crate") if False else body
write(L+'/🔮️oracle/🦀️.rs',body)
for t in ('🔬️oracle-unit','🔬️oracle-standalone'):
    move(f'{M}/🧪️tests/{t}/🦀️.rs',f'{L}/🔮️oracle/🧪️tests/{t}/🦀️.rs'); os.rmdir(f'{M}/🧪️tests/{t}')

for d in ('🌳bounding-volume','🏷️classification','✂️planar-section'):
    move(f'{Q}/{d}',f'{L}/{d}')
for d in ('🧭️face-samples-and-closest-point','🗺️uv-polygons'):
    move(f'{M}/{d}',f'{L}/{d}')

p=L+'/🗺️uv-polygons/🦀️.rs'; s=read(p)
s=sub(s," See [`super`].\n\nuse super::*;\n","\n\nuse semio_framework_3d_brep_curve::Curve3;\nuse semio_framework_3d_brep_representation::error::KernelError;\nuse semio_framework_3d_brep_representation::topology::Body;\nuse semio_framework_3d_brep_surface::{surface_ops, Surface};\nuse semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec3};\n")
for f in ('loop_uv_polygon','loop_uv_polygon_with','point_in_uv_polygon'):
    s=sub(s,f"pub(super) fn {f}(",f"pub fn {f}(")
write(p,s)

p=L+'/🧭️face-samples-and-closest-point/🦀️.rs'; s=read(p)
s=sub(s,"the face sample points, the full sphere recognition and the closest point on a face, its plane and its boundary. See [`super`].\n\nuse super::*;\n",
"the face sample points, the full sphere recognition and the closest point on a face, its plane, its boundary and a solid.\n\nuse crate::uv_polygons::{loop_uv_polygon, point_in_uv_polygon, surface_uv};\nuse semio_framework_3d_brep_curve::curve_ops;\nuse semio_framework_3d_brep_representation::arena::{FaceId, SolidId};\nuse semio_framework_3d_brep_representation::error::KernelError;\nuse semio_framework_3d_brep_representation::topology::Body;\nuse semio_framework_3d_brep_surface::{surface_ops, Surface};\nuse semio_framework_3d_brep_vector::{Pnt2, Pnt3};\n")
s=sub(s,"pub(super) fn full_sphere(","pub fn full_sphere(")
surface_fn=sub(surface_fn,"pub(super) fn face_surface(","pub fn face_surface(")
surface_fn=sub(surface_fn,"pub fn face_surface(","pub fn face_surface(")
surface_fn=surface_fn.replace("\npub fn face_surface","\npub fn face_surface")
s=s.rstrip("\n")+"\n\n// #region 🔖️Solid\n/// 🏄️ The support surface of `face`.\n"+surface_fn+"\n"+on_solid+"// #endregion 🔖️Solid\n"
write(p,s)

p=L+'/🌳bounding-volume/🦀️.rs'; write(p,sub(read(p),"use crate::mass_properties::closest_point_on_face;","use crate::face_samples_and_closest_point::closest_point_on_face;"))
p=L+'/🏷️classification/🦀️.rs'; write(p,sub(read(p),"use crate::mass_properties::closest_point_on_solid;","use crate::face_samples_and_closest_point::closest_point_on_solid;"))
p=L+'/🏷️classification/🧪️tests/🔬️unit/🦀️.rs'; write(p,sub(read(p),"crate::mass_properties::oracle::","crate::oracle::"))

write(L+'/🦀️.rs','''//! 🛰️ Where a point lies in a boundary representation: face loop UV polygons, closest points, bounding volume
//! hierarchies, point classification and planar sections, with the closed-form test oracle. Trim classification, the
//! closest point and the face hierarchy close over each other. `semio-framework-3d-brep-queries` re-exports every module
//! under its own paths and measures on top of them.

#[path = "🌳bounding-volume/🦀️.rs"]
pub mod bounding_volume;
#[path = "🏷️classification/🦀️.rs"]
pub mod classification;
#[path = "🧭️face-samples-and-closest-point/🦀️.rs"]
pub mod face_samples_and_closest_point;
#[path = "🔮️oracle/🦀️.rs"]
pub mod oracle;
#[path = "✂️planar-section/🦀️.rs"]
pub mod planar_section;
#[path = "🗺️uv-polygons/🦀️.rs"]
pub mod uv_polygons;
''')

r=read(Q+'/🦀️.rs')
a=r.index('#[path = "🌳bounding-volume')
r=r[:a].replace("//! 💡️ Measuring boundary-representation queries of the 3D kernel: bounding volumes, point classification and mass\n//! properties, which close over each other.","//! 💡️ Measuring boundary-representation queries of the 3D kernel: mass properties and distances, on top of the\n//! bounding volumes, point classification and planar sections of `semio-framework-3d-brep-queries-location`.")
r+=f'''pub use {LC}::{{bounding_volume, classification, planar_section}};
#[path = "📏mass-properties/🦀️.rs"]
pub mod mass_properties;
'''
write(Q+'/🦀️.rs',r)

root=sub(root,"//! 📏️ Divergence-theorem mass properties, axis-aligned bounds, and solid distance/classify\n//! queries on `SemioBrepSnapshot`'s arena `Body`. `oracle` (below) is a closed-form ground\n//! truth used only by tests — deliberately independent of this module's own algorithms.",
"//! 📏️ Divergence-theorem mass properties, axis-aligned bounds, and solid distance/classify\n//! queries on `SemioBrepSnapshot`'s arena `Body`. `oracle` is a closed-form ground truth used\n//! only by tests — deliberately independent of this module's own algorithms.")
root=sub(root,"use semio_framework_3d_brep_surface::surface_ops;\n","")
root=sub(root,"use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec3};\n",f"""use semio_framework_3d_brep_vector::{{Pnt2, Pnt3, Vec3}};
use {LC}::face_samples_and_closest_point::{{face_surface, full_sphere}};
pub use {LC}::face_samples_and_closest_point::{{closest_point_on_face, closest_point_on_solid, face_sample_points}};
pub use {LC}::oracle;
use {LC}::uv_polygons::loop_uv_polygon_with;
pub use {LC}::uv_polygons::{{coedge_sample_count, coedge_uv_sample, loop_uv_signed_area, surface_uv, unwrap_u}};
""")
root=sub(root,"pub use face_edge_and_solid_distance::{closest_point_on_solid, distance_solid_solid,","pub use face_edge_and_solid_distance::{distance_solid_solid,")
root=sub(root,"use loop_areas_and_volume_moments::{face_surface, face_volume_moments, loop_area};","use loop_areas_and_volume_moments::{face_volume_moments, loop_area};")
for mod_,tail in (('uv_polygons','#[path = "📦️axis-bounds'),):
    a=root.index('#[path = "🗺️uv-polygons/🦀️.rs"]'); b=root.index(tail)
    root=root[:a]+root[b:]
write(M+'/🦀️.rs',root)
write(M+'/📍️face-edge-and-solid-distance/🦀️.rs',face)
write(M+'/🔁️loop-areas-and-volume-moments/🦀️.rs',loops)

p=Q+'/🧪️tests/🥣️companion/🦀️.rs'; write(p,sub(read(p),'"../../🌳bounding-volume/🧪️tests/🔬️unit/🦀️.rs"','"../../📍️location/🌳bounding-volume/🧪️tests/🔬️unit/🦀️.rs"'))

write(L+'/📦️packages/🦀️rust/Cargo.toml','''[package]
workspace = "../../../../../../.."
name = "semio-framework-3d-brep-queries-location"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Point location queries of the 3D boundary-representation kernel - face UV polygons, closest points, bounding volumes, point classification and planar sections"

[lints]
workspace = true

[package.metadata.semio]
role = "framework"

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-3d-brep-vector.workspace = true
semio-framework-3d-brep-tolerance.workspace = true
semio-framework-3d-brep-surface.workspace = true
semio-framework-3d-brep-intersect.workspace = true
semio-framework-3d-brep-curve.workspace = true
semio-framework-3d-brep-representation.workspace = true

[dev-dependencies]
semio-framework-3d-brep-construction.workspace = true
semio-framework-async-macros.workspace = true
''')
