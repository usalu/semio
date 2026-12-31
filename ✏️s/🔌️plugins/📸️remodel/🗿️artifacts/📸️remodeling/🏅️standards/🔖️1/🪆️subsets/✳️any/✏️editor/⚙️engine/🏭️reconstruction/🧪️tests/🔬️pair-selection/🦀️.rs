use super::*;

/// 🎡️ Pictures of a capture that walks `rounds` times around a ring of landmarks: picture `i` sees the landmarks ahead
/// of its bearing, each descriptor with a few bits of noise.
fn ring_capture(pictures: usize, rounds: usize) -> Vec<Vec<remodeling_feature::Descriptor256>> {
    const LANDMARKS: u64 = 1_200;
    const SEEN: u64 = 300;
    let scramble = |value: u64| {
        let mixed = (value ^ 0x9E37_79B9_7F4A_7C15).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        (mixed ^ (mixed >> 31)).wrapping_mul(0x94D0_49BB_1331_11EB)
    };
    (0..pictures)
        .map(|picture| {
            let start = (picture * rounds) as u64 * LANDMARKS / pictures as u64;
            (0..SEEN)
                .map(|offset| {
                    let landmark = (start + offset) % LANDMARKS;
                    let mut words: [u64; 4] = std::array::from_fn(|word| scramble(landmark * 4 + word as u64));
                    let noise = scramble(landmark * 1_000 + picture as u64);
                    words[(noise % 4) as usize] ^= (1 << (noise >> 8 & 63)) | (1 << (noise >> 16 & 63));
                    remodeling_feature::Descriptor256(words)
                })
                .collect()
        })
        .collect()
}

fn select(capture: Vec<Vec<remodeling_feature::Descriptor256>>) -> Vec<(usize, usize)> {
    let mut engine = ReconstructionEngine::new(&EngineParams { sequential_window: 8, ..EngineParams::default() });
    engine.descriptors_per_frame = capture;
    let mut units = 1;
    while !engine.step_build_match_pairs() {
        units += 1;
    }
    assert!(units <= 2 * engine.descriptors_per_frame.len() + 1, "selection took {units} units");
    engine.match_pairs
}

#[test]
fn a_small_capture_is_matched_exhaustively() {
    assert_eq!(select(ring_capture(17, 1)).len(), 136);
}

/// 🕸️ Pairs grow with the pictures, not with their square.
#[test]
fn pairs_per_picture_stay_constant_as_the_capture_grows() {
    for pictures in [60, 120, 240] {
        let pairs = select(ring_capture(pictures, 1));
        assert!(pairs.len() <= 16 * pictures, "{} pairs for {pictures} pictures", pairs.len());
        assert!(pairs.len() >= 8 * pictures - 40, "{} pairs for {pictures} pictures", pairs.len());
    }
}

/// 🔁️ A second round around the object meets the first one, and the end of a round meets its start.
#[test]
fn alike_pictures_far_apart_in_capture_order_are_paired() {
    let pictures = 120;
    let pairs: std::collections::BTreeSet<(usize, usize)> = select(ring_capture(pictures, 2)).into_iter().collect();
    let revisited = (0..pictures / 2).filter(|&first| (first + pictures / 2 - 1..=first + pictures / 2 + 1).any(|second| second < pictures && pairs.contains(&(first, second)))).count();
    assert!(revisited >= pictures / 2 - 3, "only {revisited} of {} revisits are paired: {pairs:?}", pictures / 2);
}

/// 🌲️ A ring of views whose neighbours match strongly, two of which also matched two views across the ring as if they
/// saw the same surface: those four pairs agree with each other and are the only ones to go.
#[test]
fn a_self_consistent_cluster_of_look_alike_pairs_is_rejected_and_no_right_pair() {
    type Rotation = semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::So3;
    let pictures = 30;
    let turn = |index: usize| Rotation::exp([0.0, std::f64::consts::TAU * index as f64 / pictures as f64, 0.0]);
    let look_alike = [(13, 24), (13, 25), (14, 24), (14, 25)];
    let mut engine = ReconstructionEngine::new(&EngineParams::default());
    let mut pairs: Vec<(usize, usize, usize)> = (0..pictures).flat_map(|first| (1..=3).map(move |step| (first, (first + step) % pictures, 600 / step))).map(|(a, b, strength)| (a.min(b), a.max(b), strength)).collect();
    pairs.extend(look_alike.iter().map(|&(a, b)| (a, b, 110)));
    for &(first, second, strength) in &pairs {
        let mistaken = if look_alike.contains(&(first, second)) { Rotation::exp([0.0, 2.1, 0.0]) } else { Rotation::identity() };
        engine.pair_rotations.insert((first, second), mistaken.semio_compose_rs(&turn(second).semio_compose_rs(&turn(first).inverse())));
        engine.pairwise_matches.push((first, second, vec![remodeling_feature::Match { a: 0, b: 0, distance: 0 }; strength]));
    }
    engine.reject_inconsistent_pairs();
    let rejected: Vec<(usize, usize)> = engine.pairwise_matches.iter().filter(|pair| pair.2.is_empty()).map(|pair| (pair.0, pair.1)).collect();
    assert_eq!(rejected, look_alike);
}

/// 🗿️ Two frames of a video in which the camera only turned by a hair keep their matches as track links, and seed nothing;
/// two views with parallax are left to the epipolar check.
#[test]
fn a_pair_without_movement_keeps_its_matches_and_one_with_parallax_is_not_taken_for_it() {
    let intrinsics = remodeling_camera::Intrinsics { fx: 500.0, fy: 500.0, cx: 320.0, cy: 240.0, skew: 0.0, distortion: remodeling_camera::Distortion::None };
    let points: Vec<[f64; 3]> = (0..400).map(|index| [(index % 20) as f64 * 0.1 - 1.0, (index / 20) as f64 * 0.1 - 1.0, 4.0 + (index % 7) as f64 * 0.4]).collect();
    let seen = |point: [f64; 3]| [500.0 * point[0] / point[2] + 320.0, 500.0 * point[1] / point[2] + 240.0];
    let turned: Vec<([f64; 2], [f64; 2])> = points.iter().map(|&point| (seen(point), seen([point[0] * 0.01_f64.cos() + point[2] * 0.01_f64.sin(), point[1], point[2] * 0.01_f64.cos() - point[0] * 0.01_f64.sin()]))).collect();
    let moved: Vec<([f64; 2], [f64; 2])> = points.iter().map(|&point| (seen(point), seen([point[0] + 0.3, point[1], point[2]]))).collect();
    let identical: Vec<([f64; 2], [f64; 2])> = points.iter().map(|&point| (seen(point), seen(point))).collect();
    for still in [&turned, &identical] {
        let (_, explained) = still_rotation(still, &intrinsics, &intrinsics, 0.003).expect("no movement");
        assert_eq!(explained.len(), points.len());
    }
    assert!(still_rotation(&moved, &intrinsics, &intrinsics, 0.003).is_none());
}

/// 🔁️ A ring whose neighbouring rotations are each measured two degrees short drifts by a radian once around; the pairs
/// that close it are right and stay.
#[test]
fn the_pairs_that_close_a_drifting_loop_are_kept() {
    type Rotation = semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::So3;
    let pictures = 30;
    let mut engine = ReconstructionEngine::new(&EngineParams::default());
    for first in 0..pictures {
        for step in 1..=2 {
            let second = (first + step) % pictures;
            let (low, high) = (first.min(second), first.max(second));
            let measured = step as f64 * (std::f64::consts::TAU / pictures as f64 - 0.034);
            let turn = Rotation::exp([0.0, if low == first { measured } else { -measured }, 0.0]);
            engine.pair_rotations.insert((low, high), turn);
            engine.pairwise_matches.push((low, high, vec![remodeling_feature::Match { a: 0, b: 0, distance: 0 }; 600 / step]));
        }
    }
    engine.reject_inconsistent_pairs();
    assert_eq!(engine.pairwise_matches.iter().filter(|pair| pair.2.is_empty()).count(), 0);
}

/// ⚖️ However many tracks the earlier pictures fill, every later picture keeps its own, and the tracks as a whole grow
/// with the pictures.
#[test]
fn every_picture_keeps_its_share_of_tracks() {
    let pictures = 40;
    let mut engine = ReconstructionEngine::new(&EngineParams::default());
    for first in 0..pictures - 1 {
        let matches = (0..900).map(|keypoint| remodeling_feature::Match { a: keypoint, b: 10_000 + keypoint, distance: 0 }).collect();
        engine.pairwise_matches.push((first, first + 1, matches));
    }
    let tracks = loop {
        if let Some(tracks) = engine.step_build_tracks() {
            break tracks.tracks;
        }
    };
    let held = |picture: usize| tracks.iter().filter(|track| track.iter().any(|entry| entry.0 == picture)).count();
    assert!((0..pictures).all(|picture| held(picture) >= TRACKS_PER_PICTURE), "{:?}", (0..pictures).map(held).collect::<Vec<_>>());
    assert!(tracks.len() <= TRACKS_PER_PICTURE * pictures, "{}", tracks.len());
}

/// 🔀️ Photos in no particular order: the pictures most alike supply the partners, so the pairs that truly share a view
/// connect the whole capture, though its order says nothing about who those are.
#[test]
fn a_shuffled_ring_gets_a_connected_pair_graph() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔀️shuffled-ring.json")).expect("fixture");
    let number = |key: &str| law[key].as_u64().expect("number") as usize;
    let (stride, reach, partners) = (number("stride"), number("sharedViewLandmarks"), number("minimumPartners"));
    for pictures in law["pictures"].as_array().expect("pictures").iter().map(|value| value.as_u64().expect("count") as usize) {
        let ordered = ring_capture(pictures, 1);
        let place = |picture: usize| picture * stride % pictures;
        let mut engine = ReconstructionEngine::new(&EngineParams::default());
        engine.descriptors_per_frame = (0..pictures).map(|picture| ordered[place(picture)].clone()).collect();
        while !engine.step_build_match_pairs() {}
        let mut group: Vec<usize> = (0..pictures).collect();
        let mut held = vec![0; pictures];
        for &(first, second) in &engine.match_pairs {
            let apart = place(first).abs_diff(place(second));
            if apart.min(pictures - apart) * 1_200 > reach * pictures {
                continue;
            }
            held[first] += 1;
            held[second] += 1;
            let (mut one, mut other) = (first, second);
            while group[one] != one {
                one = group[one];
            }
            while group[other] != other {
                other = group[other];
            }
            group[one] = other;
        }
        assert_eq!((0..pictures).filter(|&picture| group[picture] == picture).count(), 1, "{pictures} pictures fall apart");
        assert!(held.iter().all(|&count| count >= partners), "{pictures} pictures: {held:?}");
    }
}

/// 🥀️ A pair at chance level is given up early, a pair that may still be kept is not.
#[test]
fn a_pair_at_chance_level_is_given_up_after_a_few_hypotheses() {
    for (attempts, inliers, given_up) in [(7, 0, false), (8, 6, true), (8, 7, false), (16, 7, true), (16, 8, false), (24, 8, true), (24, 9, false), (64, 12, false)] {
        assert_eq!(verification_hopeless(attempts, inliers), given_up, "{attempts} hypotheses, {inliers} inliers");
    }
}
