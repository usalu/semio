#[path="../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/src/lib.rs"] mod simulation;
pub use simulation::*;
fn main() {
    let mut scene = default_scene();
    scene.sources[0].position = Position { x: 2.0, y: 3.0, z: 1.0 };
    scene.sources[0].heading = 90.0;
    scene.sources[0].directivity = Directivity::Cardioid;
    scene.receivers[0].position = Position { x: 7.3, y: 6.1, z: 2.1 };
    let result = simulate(&scene).unwrap();
    let pair = &result.pairs[0];
    println!("cursor,{}",std::mem::size_of::<specular::SpecularCursor>());
    let high = specular::analyze(&scene, "source-1", "receiver-1", 7).unwrap();
    println!("specular,{:.17e},{:.17e},{:.17e}", high.broadband.direct_to_reverberant.unwrap(), high.broadband.clarity50.unwrap(), high.broadband.centre_time.unwrap());
    for p in std::iter::once(&pair.direct).chain(pair.reflections.iter()) {
        let first = p.points.first().copied().unwrap_or(scene.receivers[0].position);
        println!("{},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e}",p.order,p.distance,first.x,first.y,first.z,p.energy);
    }
}
