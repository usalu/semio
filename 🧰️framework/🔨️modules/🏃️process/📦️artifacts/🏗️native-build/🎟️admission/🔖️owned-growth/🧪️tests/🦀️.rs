use super::{Capability, Client};

const SOURCE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INPUT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const OTHER: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

#[test]
fn no_detach_without_exact_attachment_and_capacity_timeout() {
    for row in include_str!("wrapper.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, attach, pending, timeout, cancelled, ack, sends, proves] = fields.as_slice() else { panic!("{row}") };
        let cap = Capability::verified(2, SOURCE.into(), INPUT.into()).unwrap();
        let stale = Capability::verified(3, SOURCE.into(), OTHER.into()).unwrap();
        let mut client = Client::new(&cap);
        let attached = match *attach {
            "exact" => client.attached(&cap.frame("growth-attached")),
            "stale" => client.attached(&stale.frame("growth-attached")),
            "absent" => false,
            _ => panic!("{name}"),
        };
        if attached {
            match *pending {
                "exact" => assert!(client.growth_pending(&cap.frame("growth-pending"))),
                "stale" => assert!(!client.growth_pending(&stale.frame("growth-pending"))),
                "ordinary" => client.ordinary_queue(),
                "superseded" => {
                    assert!(client.growth_pending(&cap.frame("growth-pending")));
                    client.ordinary_queue();
                }
                _ => panic!("{name}"),
            }
        }
        let detach = client.detach_at_capacity_timeout(*timeout == "yes", *cancelled == "yes");
        assert_eq!(detach.as_deref(), (*sends == "yes").then(|| cap.frame("growth-detach")).as_deref(), "{name}");
        let acknowledged = match *ack {
            "exact" => client.detached(&cap.frame("growth-detached")),
            "stale" => client.detached(&stale.frame("growth-detached")),
            "absent" => false,
            _ => panic!("{name}"),
        };
        assert_eq!(acknowledged, *proves == "yes", "{name}");
        assert!(client.detach_at_capacity_timeout(false, true).is_none());
    }
}

#[test]
fn verified_capability_rejects_unscoped_or_unbounded_inputs() {
    for (attempt, source, input) in [(0, SOURCE, INPUT), (u64::MAX, SOURCE, INPUT), (2, "", INPUT), (2, SOURCE, ""), (2, SOURCE, &INPUT[..63])] {
        assert!(Capability::verified(attempt, source.into(), input.into()).is_none());
    }
}

#[test]
fn reserved_private_argument_comes_from_the_authored_schema() {
    assert_eq!(super::reserved_argument(), Some("--semio-owned-compiler-v1"));
}
