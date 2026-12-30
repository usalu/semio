import os,shutil
R='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations'
S='/private/tmp/claude-501/s/570836594161/scratchpad/backup-brep-construction'
assert not os.path.exists(S)
os.makedirs(S)
for d in ['🔺️euler','⏱️staged','🔁️transform','📦️packages','🧪️tests','🧱️primitives','🧵️sew']: shutil.copytree(R+'/'+d,S+'/'+d)
shutil.copy2(R+'/🦀️.rs',S+'/🦀️.rs')
L=R+'/✏️editors'
os.makedirs(L+'/📦️packages/🦀️rust')
for d in ['🔺️euler','⏱️staged','🔁️transform']: os.rename(R+'/'+d,L+'/'+d)
def rd(p): return open(p,encoding='utf-8').read()
def wr(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w',encoding='utf-8').write(s)
def sub(p,a,b,n=1):
    s=rd(p); assert s.count(a)==n,(p,a,s.count(a)); wr(p,s.replace(a,b))

wr(L+'/🦀️.rs','''//! ✏️ The editing units below the constructive operations: the checked euler editors, the staged-operation contract and
//! the transforms. `semio-framework-3d-brep-construction` re-exports all three and builds primitives and sewing on them.
#[path = "🔺️euler/🦀️.rs"]
pub mod euler;
#[path = "⏱️staged/🦀️.rs"]
pub mod staged;
#[path = "🔁️transform/🦀️.rs"]
pub mod transform;
''')
wr(L+'/📦️packages/🦀️rust/Cargo.toml','''[package]
workspace = "../../../../../../.."
name = "semio-framework-3d-brep-construction-editors"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Editing units of the constructive boundary-representation operations - euler editors, the staged-operation contract and transforms"

[lints]
workspace = true

[package.metadata.semio]
role = "framework"

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-diagnostic.workspace = true
semio-framework-3d-brep-vector.workspace = true
semio-framework-3d-brep-tolerance.workspace = true
semio-framework-3d-brep-surface.workspace = true
semio-framework-3d-brep-curve.workspace = true
semio-framework-3d-brep-representation.workspace = true

[dev-dependencies]
semio-framework-3d-brep-validation.workspace = true
semio-framework-async-macros.workspace = true
''')

lib=R+'/🦀️.rs'
sub(lib,'''#[path = "🔺️euler/🦀️.rs"]
pub mod euler;
#[path = "🧱️primitives/🦀️.rs"]''','''pub use semio_framework_3d_brep_construction_editors::{euler, staged, transform};
#[path = "🧱️primitives/🦀️.rs"]''')
sub(lib,'''#[path = "⏱️staged/🦀️.rs"]
pub mod staged;
''','')
sub(lib,'''#[path = "🔁️transform/🦀️.rs"]
pub mod transform;

//#region 🧪️TestSupport
#[cfg(test)]
pub(crate) use semio_framework_3d_testing_support as test_support;
//#endregion 🧪️TestSupport
''','')
sub(lib,'''staged-operation contract, sewing and transforms. Booleans, sweeps and offsets/blends are their own crates above it.''','''staged-operation contract, sewing and transforms. Booleans, sweeps and offsets/blends are their own crates above it;
//! the euler editors, the staged contract and the transforms are the `-editors` crate below it.''')

m=R+'/📦️packages/🦀️rust/Cargo.toml'
s=rd(m)
head=s[:s.index('[dependencies]')]
wr(m,head+'''[dependencies]
semio-framework-diagnostic.workspace = true
semio-framework-3d-brep-vector.workspace = true
semio-framework-3d-brep-tolerance.workspace = true
semio-framework-3d-brep-surface.workspace = true
semio-framework-3d-brep-curve.workspace = true
semio-framework-3d-brep-validation.workspace = true
semio-framework-3d-brep-representation.workspace = true
semio-framework-3d-brep-construction-editors.workspace = true

[dev-dependencies]
semio-framework-async-macros.workspace = true
serde_json.workspace = true
''')

# transform: its tests use the primitives above, so the companion crate compiles them
t=L+'/🔁️transform/🦀️.rs'
sub(t,'''#[cfg(test)]
use semio_framework_3d_brep_representation::topology::history::PersistentLabel;
''','')
s=rd(t); i=s.index('// #region 🔖️Tests'); j=s.index('// #endregion 🔖️Tests\n')+len('// #endregion 🔖️Tests\n')
assert not s[j:].strip()
wr(t,s[:i].rstrip()+'\n')
tt=L+'/🔁️transform/🧪️tests/🔬️unit/🦀️.rs'
sub(tt,'''use super::*;
use crate::primitives::{make_box, make_cylinder, make_sphere};
''','''use semio_framework_3d_brep_construction::euler::add_shell;
use semio_framework_3d_brep_construction::primitives::{make_box, make_cylinder, make_sphere};
use semio_framework_3d_brep_construction::transform::*;
use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId};
use semio_framework_3d_brep_representation::topology::history::{OpRecorder, PersistentLabel};
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_vector::matrix::Affine3;
''')

e=L+'/🔺️euler/🧪️tests/🔬️unit/🦀️.rs'
s=rd(e)
a=s.index('#[semio_framework_async_macros::async_test]\nasync fn split_rectangle_face_into_two')
b=s.index('#[semio_framework_async_macros::async_test]\nasync fn split_rejects_missing_face')
planar=s[a:b]
s=s[:a]+s[b:]
x=s.index('    let face =\n        crate::primitives::make_planar_face_from_points'); y=s.index('    let outer = body.faces.get(face)',x)
s=s[:x]+'    let solid = build_tetrahedron(&mut body, &mut rec);\n    let face = body.solid_faces(solid)[0];\n'+s[y:]
s=s.replace('use crate::primitives::{make_planar_face_from_wire, make_rectangle_wire};\nuse semio_framework_3d_brep_validation::validate_body;\n','')
assert 'validate_body' not in s and 'primitives::' not in s and 'make_rectangle' not in s
wr(e,s)
wr(L+'/🔺️euler/🧪️tests/🔬️planar-split/🦀️.rs','''//! 🪓️ Laws of [`split_planar_face_by_line`] on faces the primitives build.

use semio_framework_3d_brep_construction::euler::split_planar_face_by_line;
use semio_framework_3d_brep_construction::primitives::{make_planar_face_from_wire, make_rectangle_wire};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_validation::validate_body;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

'''+planar.rstrip()+'\n')
# if no validate_body remains in the unit file, the dev dependency is only needed when it names it
if 'semio_framework_3d_brep_validation::' not in s:
    sub(L+'/📦️packages/🦀️rust/Cargo.toml','semio-framework-3d-brep-validation.workspace = true\n','')
sub(L+'/🔺️euler/🏗️topology-editors/🦀️.rs','[`semio_framework_3d_brep_validation::validate_body`]','`validate_body`')
for f in ['⛓️face-chain-splits','🏗️topology-editors']:
    p=L+'/🔺️euler/'+f+'/🦀️.rs'
    q=rd(p).replace('[`crate::boolean`]','the boolean').replace('[`crate::primitives`]','the primitives'); wr(p,q)

c=R+'/🧪️tests/🔬️unit/🦀️.rs'
sub(c,'''#[path = "../../🧵️sew/🧪️tests/🔬️heal/🦀️.rs"]
mod sew_heal_tests;''','''#[path = "../../🧵️sew/🧪️tests/🔬️heal/🦀️.rs"]
mod sew_heal_tests;
#[path = "../../✏️editors/🔺️euler/🧪️tests/🔬️planar-split/🦀️.rs"]
mod euler_planar_split_tests;
#[path = "../../✏️editors/🔁️transform/🧪️tests/🔬️unit/🦀️.rs"]
mod transform_tests;''')
