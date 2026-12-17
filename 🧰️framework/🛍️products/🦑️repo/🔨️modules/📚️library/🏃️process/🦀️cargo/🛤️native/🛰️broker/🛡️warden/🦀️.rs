//! 🛡️ Distinguishes a cold compiler broker from a broker that lost its observed Warden feed.

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Signal { Bootstrap, Observed, Lost }

#[derive(Default)]
pub(super) struct Monitor { latest: Option<u64> }

impl Monitor {
    pub(super) fn observe(&mut self, began: u64, now: u64, maximum_age: u64, publication: Option<u64>) -> Signal {
        let fresh = publication.filter(|&at| now.checked_sub(at).is_some_and(|age| age <= maximum_age) && self.latest.is_none_or(|latest| at >= latest));
        if let Some(at) = fresh {
            if at >= began { self.latest = Some(at); }
            return Signal::Observed;
        }
        if self.latest.is_some() { Signal::Lost } else { Signal::Bootstrap }
    }
}

#[cfg(test)]
#[test]
fn cold_bootstrap_and_lost_telemetry_follow_the_publication_sequence() {
    let mut monitor = Monitor::default();
    for row in include_str!("../🧪️tests/🔣️warden.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, began, now, maximum_age, publication, expected] = fields.as_slice() else { panic!("{row}") };
        let observed = monitor.observe(began.parse().unwrap(), now.parse().unwrap(), maximum_age.parse().unwrap(), publication.parse().ok());
        let name_of = |signal| match signal { Signal::Bootstrap => "bootstrap", Signal::Observed => "observed", Signal::Lost => "lost" };
        assert_eq!(name_of(observed), *expected, "{name}");
    }
}
