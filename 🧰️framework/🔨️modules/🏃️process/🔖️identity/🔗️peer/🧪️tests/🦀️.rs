use super::{OwnerObservation, capture};

#[test]
fn observation_requires_a_stable_positive_kernel_peer_and_birth() {
    for row in include_str!("peers.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, first_pid, second_pid, first_birth, second_birth, first_boot, second_boot, reported_pid, accepted] = fields.as_slice() else {
            panic!("{row}");
        };
        let mut pids = [*first_pid, *second_pid].into_iter();
        let mut births = [(*first_birth, *first_boot), (*second_birth, *second_boot)].into_iter();
        let result = capture(
            || pids.next()?.parse().ok(),
            |_| {
                let (birth, boot) = births.next()?;
                Some(OwnerObservation { pid: reported_pid.parse().ok()?, start_ms: birth.parse().ok()?, boot_at_ms: boot.parse().ok()?, now_ms: 9999 })
            },
        );
        assert_eq!(result.is_some(), *accepted == "yes", "{name}");
    }
}
