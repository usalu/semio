//! 🧪 Model the retained pre-paint decision; production still needs its original owner loan.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Preparation { Unmanaged, Pending, Installed, Stale }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step { Pending, PaintLegacy, PaintManaged, Fault }

fn route(installed: bool, preparation: Preparation) -> Step {
    if installed { return Step::PaintManaged; }
    match preparation {
        Preparation::Unmanaged => Step::PaintLegacy,
        Preparation::Pending | Preparation::Installed => Step::Pending,
        Preparation::Stale => Step::Fault,
    }
}

#[derive(Default)]
struct Owner { held: bool, output: bool, retiring: bool }
impl Owner {
    fn install(&mut self, paid: bool, cancelled: bool) -> Preparation {
        if cancelled { self.retiring = true; return Preparation::Stale; }
        if !self.held || !paid { return Preparation::Pending; }
        self.held = false;
        self.output = true;
        Preparation::Installed
    }
    fn close(&mut self, paid: bool) {
        if self.retiring && paid { self.held = false; self.retiring = false; }
    }
}

#[test]
fn ordinary_slot_keeps_legacy_route() {
    assert_eq!(route(false, Preparation::Unmanaged), Step::PaintLegacy);
}
#[test]
fn managed_never_falls_through_while_preparing() {
    let mut owner=Owner{held:true,..Default::default()};
    assert_eq!(route(false,owner.install(false,false)),Step::Pending);
    assert!(owner.held && !owner.output);
    assert_eq!(route(false,owner.install(true,false)),Step::Pending);
    assert!(!owner.held && owner.output);
    assert_eq!(route(owner.output,Preparation::Unmanaged),Step::PaintManaged);
}
#[test]
fn cancellation_retains_producer_until_paid_close() {
    let mut owner=Owner{held:true,..Default::default()};
    assert_eq!(route(false,owner.install(true,true)),Step::Fault);
    owner.close(false);assert!(owner.held);
    owner.close(true);assert!(!owner.held);
}
