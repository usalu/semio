$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '../../../../../../..')).Path
$sourcePath = Join-Path $repoRoot '🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🦀️.rs'
$fixturePath = Join-Path $repoRoot '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/pointer-plane.json'
$source = [IO.File]::ReadAllText($sourcePath)
$match = [regex]::Match($source, '(?s)pub fn world3d_axis_plane_pick\(.*?\n\}')
if (!$match.Success) { throw 'The production projection function was not found' }
$cases = (Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json).cases
$tests = foreach ($case in $cases) {
    $axis = @{ x = 0; y = 1; z = 2 }[$case.axis]
    $coordinate = ([double]$case.coordinate).ToString('R', [Globalization.CultureInfo]::InvariantCulture)
    "let p=world3d_axis_plane_pick(&session,&camera,50.0,50.0,$axis,${coordinate}_f32).unwrap(); assert_eq!(p[$axis],${coordinate}_f32); let t=10.0_f32-${coordinate}_f32; for i in 0..3 { assert!((p[i]-(10.0-t)).abs()<1e-5); }"
}
$prefix = @'
#[derive(Clone,Copy)] struct Vector([f32;3]);
impl Vector { fn to_array(self)->[f32;3]{self.0} }
struct WorldSessionState;
struct Orbit;
impl Orbit { fn to_camera(&self){} }
struct WorldCameraState { orbit:Orbit, projection_spec:() }
struct Rect { w:f32,h:f32 }
fn pointer_in_pick_rect(_: &WorldSessionState,x:f32,y:f32)->Option<(f32,f32,Rect)>{(x>=0.0&&x<=100.0&&y>=0.0&&y<=100.0).then_some((x,y,Rect{w:100.0,h:100.0}))}
mod ui_scene { pub mod math { pub fn projection_spec_ray_from_screen(_: &(),_:(),x:f32,_:f32,_:f32,_:f32)->(crate::Vector,crate::Vector) { if x==0.0 {(crate::Vector([10.0;3]),crate::Vector([0.0,-1.0,-1.0]))} else {(crate::Vector([10.0;3]),crate::Vector([-1.0;3]))} } } }
'@
$suffix = @"
#[test] fn portable_fixture_and_refusals() {
 let session=WorldSessionState;let camera=WorldCameraState{orbit:Orbit,projection_spec:()};
 $($tests -join "`n")
 assert!(world3d_axis_plane_pick(&session,&camera,-1.0,50.0,2,0.0).is_none());
 assert!(world3d_axis_plane_pick(&session,&camera,0.0,50.0,0,0.0).is_none());
 assert!(world3d_axis_plane_pick(&session,&camera,50.0,50.0,3,0.0).is_none());
 assert!(world3d_axis_plane_pick(&session,&camera,50.0,50.0,2,f32::NAN).is_none());
 assert!(world3d_axis_plane_pick(&session,&camera,50.0,50.0,2,11.0).is_none());
}
"@
$binary = Join-Path $PSScriptRoot '🗑️generated/pointer-plane-direct-test.exe'
$program = $prefix + "`n" + $match.Value + "`n" + $suffix
$program | rustc --edition 2021 --test -o $binary -
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $binary
exit $LASTEXITCODE
