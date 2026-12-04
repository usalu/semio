//! 🧮 Bounded metadata for an ordered prepared UI instance batch.

pub(super) const PREPARED_UI_BATCH_LIMIT: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PreparedUiBatch {
    pub layer: usize,
    pub overlay: bool,
    pub packet_overlay: bool,
    pub start: usize,
    pub count: usize,
    pub scissor: [u32; 4],
}

impl PreparedUiBatch {
    pub fn accepts(&self, layer: usize, overlay: bool, packet_overlay: bool, item: usize, scissor: [u32; 4]) -> bool {
        self.layer == layer && self.overlay == overlay && self.packet_overlay == packet_overlay && self.scissor == scissor && self.count < PREPARED_UI_BATCH_LIMIT && self.start.checked_add(self.count) == Some(item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admits_only_contiguous_matching_instances_with_bounded_stock() {
        let mut batch = PreparedUiBatch { layer: 1, overlay: false, packet_overlay: false, start: 5, count: 1, scissor: [0, 0, 20, 20] };
        assert!(batch.accepts(1, false, false, 6, [0, 0, 20, 20]));
        assert!(!batch.accepts(2, false, false, 6, [0, 0, 20, 20]));
        assert!(!batch.accepts(1, true, false, 6, [0, 0, 20, 20]));
        assert!(!batch.accepts(1, false, true, 6, [0, 0, 20, 20]));
        assert!(!batch.accepts(1, false, false, 7, [0, 0, 20, 20]));
        assert!(!batch.accepts(1, false, false, 6, [1, 0, 20, 20]));
        batch.count = PREPARED_UI_BATCH_LIMIT;
        assert!(!batch.accepts(1, false, false, 37, [0, 0, 20, 20]));
    }

    #[test]
    fn shared_cases_match_batch_admission() {
        for line in include_str!("cases.csv").lines().skip(1) {
            let values: Vec<usize> = line.split(',').map(|value| value.parse().unwrap()).collect();
            let batch = PreparedUiBatch { layer: 1, overlay: false, packet_overlay: false, start: 5, count: values[5], scissor: [0, 0, 20, 20] };
            assert_eq!(batch.accepts(values[0], values[1] != 0, values[2] != 0, values[3], [values[4] as u32, 0, 20, 20]), values[6] != 0, "{line}");
        }
    }

    #[test]
    fn shared_sequence_preserves_boundaries_and_order() {
        let mut batch: Option<PreparedUiBatch> = None;
        let mut group = 0;
        for line in include_str!("sequence.csv").lines().skip(1) {
            let v: Vec<usize> = line.split(',').map(|value| value.parse().unwrap()).collect();
            let scissor = [v[4] as u32, 0, 20, 20];
            let compatible = v[5] == 1 && batch.is_some_and(|b| b.accepts(v[0], v[1] != 0, v[2] != 0, v[3], scissor));
            if !compatible {
                group += 1;
                batch = if v[5] == 1 { Some(PreparedUiBatch { layer: v[0], overlay: v[1] != 0, packet_overlay: v[2] != 0, start: v[3], count: 1, scissor }) } else { None };
            } else {
                batch.as_mut().unwrap().count += 1;
            }
            assert_eq!(group, v[6], "{line}");
        }
    }

    #[test]
    fn shared_alpha_cases_preserve_instance_order() {
        for line in include_str!("alpha.csv").lines().skip(1) {
            let v: Vec<u32> = line.split(',').map(|value| value.parse().unwrap()).collect();
            for channel in 0..3 {
                let first = (v[channel] * v[3] + 255 * (255 - v[3]) + 127) / 255;
                let second = (v[channel + 4] * v[7] + first * (255 - v[7]) + 127) / 255;
                assert_eq!(second, v[channel + 8], "{line}");
            }
        }
    }
}
