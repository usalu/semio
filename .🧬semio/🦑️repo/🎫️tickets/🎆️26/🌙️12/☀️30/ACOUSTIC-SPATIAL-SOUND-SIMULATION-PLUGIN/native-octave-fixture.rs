//! 🎛️ Renders one independent spectral acceptance case through the native WAV API.
use semio_acoustic_simulation::{default_scene, impulse::{ImpulseCursor, ImpulseOptions, render_wav}, OCTAVE_BANDS};
use std::io::Write;

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let [reference, absorbing, frequency, duration] = arguments.as_slice() else {
        panic!("expected reference absorption, selected absorption, frequency and duration");
    };
    let mut scene = default_scene();
    scene.room.boundaries = [[reference.parse().unwrap(); 6]; 6];
    let frequency: u32 = frequency.parse().unwrap();
    if frequency != 0 {
        let band = OCTAVE_BANDS.iter().position(|&band| band == frequency).unwrap();
        for boundary in &mut scene.room.boundaries {
            boundary[band] = absorbing.parse().unwrap();
        }
    }
    let options = ImpulseOptions { duration_seconds: duration.parse().unwrap(), include_late: true };
    let wav = render_wav(&scene, "source-1", "receiver-1", &options).unwrap();
    const FRAME_LIMIT: usize = 512;
    let mut cursor = ImpulseCursor::new(&scene, "source-1", "receiver-1", &options).unwrap();
    let mut incremental = Vec::with_capacity(cursor.total_bytes());
    let mut page = [0; FRAME_LIMIT * 4];
    let mut peak_micros = 0;
    let mut turns = 0;
    loop {
        let start = std::time::Instant::now();
        let step = cursor.step_into(FRAME_LIMIT, &mut page).unwrap();
        peak_micros = peak_micros.max(start.elapsed().as_micros());
        assert!(step.frames_processed <= FRAME_LIMIT);
        incremental.extend_from_slice(&page[..step.bytes_written]);
        turns += 1;
        if step.finished { break; }
    }
    assert_eq!(incremental, wav);
    eprintln!(r#"{{"frequencyHz":{frequency},"frameLimit":{FRAME_LIMIT},"turns":{turns},"peakTurnMicros":{peak_micros}}}"#);
    std::io::stdout().write_all(&wav).unwrap();
}
