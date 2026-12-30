#[path="../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/src/lib.rs"] mod simulation;
pub use simulation::*;
fn main() {
    for (temperature, humidity) in [(-20.0,10.0),(0.0,20.0),(20.0,50.0),(35.0,70.0),(50.0,100.0)] {
        let mut room=default_scene().room;
        room.temperature=temperature; room.relative_humidity=humidity; room.air_absorption=true;
        for band in room_acoustics(&room).unwrap().bands {
            println!("{},{},{},{:.17e}",temperature,humidity,band.frequency,band.air_attenuation_db_per_meter);
        }
    }
}
