//! 🧹 Deterministic ticket-local specification of export child ownership and frame settlement.
#![allow(dead_code)]
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Id {
    DecoderPixels, DecoderSource, DecoderFrame, ImageGeometry, GeometryClips, DraftRaster, DraftObjectsBacking, DraftObjectsLease,
    DraftFrame, ColorInput, ColorPixels, ColorFrame, BundleBytes, BundleFrame, EffectBytes, EffectFrame,
    Pages, Names, Sheet, OutputBytes, OutputFrame, ExportFrame,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Location { Export, Publication, Retired }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind { Owned, Lease }
#[derive(Clone, Copy, Debug)]
struct Allocation { id: Id, size: usize, depth: usize, kind: Kind, location: Location }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Quote { items: usize, release: usize, depth: usize, work: u64 }
#[derive(Clone, Copy, Debug)]
struct Grant { items: usize, release: usize, depth: usize, work: u64 }
impl Grant {
    fn admits(self, q: Quote) -> bool { self.items >= q.items && self.release >= q.release && self.depth >= q.depth && self.work >= q.work }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Receipt { items: usize, released: usize, work: u64 }
#[derive(Debug, Eq, PartialEq)]
enum Step { Pending, Progress(Receipt), Refused(Receipt), Complete }
#[derive(Default)]
struct Ledger { released: BTreeMap<Id, usize>, returned_leases: BTreeSet<Id> }
impl Ledger {
    fn record(&mut self, a: &Allocation) -> Receipt {
        assert_eq!(a.location, Location::Export);
        match a.kind {
            Kind::Owned => { assert!(self.released.insert(a.id, a.size).is_none()); }
            Kind::Lease => { assert!(self.returned_leases.insert(a.id)); }
        }
        Receipt { items: 1, released: if a.kind == Kind::Owned { a.size } else { 0 }, work: 1 }
    }
}

/// 🧱 Stub child roots correspond to retained fields, with decoder first and its borrowed layer lease last.
struct Workspace {
    sheet: Vec<Allocation>,
    pages: Vec<Allocation>,
    names: Vec<Allocation>,
    draft: Vec<Allocation>,
    color: Vec<Allocation>,
    effects: Vec<Allocation>,
    bundle: Vec<Allocation>,
    output: Vec<Allocation>,
    closing: bool,
    frame_settled: bool,
}
impl Workspace {
    fn selected(&self) -> Option<&Allocation> {
        self.draft.iter().chain(&self.color).chain(&self.bundle).chain(&self.effects)
            .chain(&self.output).chain(&self.names).chain(&self.pages).chain(&self.sheet)
            .find(|a| a.location == Location::Export)
    }
    fn selected_mut(&mut self) -> Option<&mut Allocation> {
        self.draft.iter_mut().chain(&mut self.color).chain(&mut self.bundle).chain(&mut self.effects)
            .chain(&mut self.output).chain(&mut self.names).chain(&mut self.pages).chain(&mut self.sheet)
            .find(|a| a.location == Location::Export)
    }
    fn terminal_is_empty(&self) -> bool { self.closing && self.selected().is_none() }
    fn begin_close(&mut self) { self.closing = true; }
    fn transfer_output(&mut self) -> Result<(), &'static str> {
        if self.closing { return Err("publication after close"); }
        if self.output.iter().any(|a| a.location != Location::Export) { return Err("output already moved"); }
        for a in &mut self.output { a.location = Location::Publication; }
        Ok(())
    }
    fn quote(&self) -> Option<Quote> {
        self.selected().map(|a| Quote { items: 1, release: if a.kind == Kind::Owned { a.size } else { 0 }, depth: a.depth, work: 1 })
    }
    fn close_step(&mut self, grant: Grant, ledger: &mut Ledger, refuse_after_effect: bool) -> Step {
        if !self.closing { return Step::Pending; }
        let Some(q) = self.quote() else { return Step::Complete; };
        if !grant.admits(q) { return Step::Pending; }
        let a = self.selected_mut().unwrap();
        let receipt = ledger.record(a);
        a.location = Location::Retired;
        if refuse_after_effect { Step::Refused(receipt) } else { Step::Progress(receipt) }
    }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(13) }
    fn settle_frame(&mut self, grant: Grant, ledger: &mut Ledger) -> Step {
        let Some(bytes) = self.terminal_frame_release_bytes() else { return Step::Pending; };
        if self.frame_settled { return Step::Complete; }
        let quote = Quote { items: 1, release: bytes, depth: 1, work: 1 };
        if !grant.admits(quote) { return Step::Pending; }
        let a = Allocation { id: Id::ExportFrame, size: bytes, depth: 1, kind: Kind::Owned, location: Location::Export };
        let receipt = ledger.record(&a); self.frame_settled = true; Step::Progress(receipt)
    }
}
fn owned(id: Id, size: usize, depth: usize) -> Allocation { Allocation { id, size, depth, kind: Kind::Owned, location: Location::Export } }
fn lease(id: Id, depth: usize) -> Allocation { Allocation { id, size: 0, depth, kind: Kind::Lease, location: Location::Export } }
fn fixture() -> Workspace {
    Workspace {
        sheet: vec![owned(Id::Sheet, 5, 2)], pages: vec![owned(Id::Pages, 7, 2)], names: vec![owned(Id::Names, 11, 2)],
        draft: vec![owned(Id::DecoderPixels, 17, 5), owned(Id::DecoderSource, 19, 5), owned(Id::DecoderFrame, 3, 4), owned(Id::ImageGeometry, 2, 3), owned(Id::GeometryClips, 5, 4), owned(Id::DraftRaster, 23, 3), owned(Id::DraftObjectsBacking, 47, 4), lease(Id::DraftObjectsLease, 3), owned(Id::DraftFrame, 3, 2)],
        color: vec![owned(Id::ColorInput, 31, 3), owned(Id::ColorPixels, 29, 3), owned(Id::ColorFrame, 3, 2)],
        effects: vec![owned(Id::EffectBytes, 31, 3), owned(Id::EffectFrame, 3, 2)],
        bundle: vec![owned(Id::BundleBytes, 37, 3), owned(Id::BundleFrame, 3, 2)],
        output: vec![owned(Id::OutputBytes, 41, 3), owned(Id::OutputFrame, 3, 2)],
        closing: false, frame_settled: false,
    }
}
fn funded() -> Grant { Grant { items: 1, release: usize::MAX, depth: 5, work: 1 } }
fn drain(w: &mut Workspace, l: &mut Ledger) -> Vec<Id> {
    let mut order = Vec::new();
    while let Some(a) = w.selected() { let id = a.id; assert!(matches!(w.close_step(funded(), l, false), Step::Progress(_))); order.push(id); }
    assert!(matches!(w.close_step(funded(), l, false), Step::Complete)); order
}
fn completed() -> Workspace {
    let mut w = fixture(); w.draft.clear(); w.color.clear(); w.effects.clear(); w.bundle.clear(); w
}
fn decoding() -> Workspace {
    let mut w = fixture(); w.color.clear(); w.effects.clear(); w.output.clear(); w
}
fn finishing() -> Workspace {
    let mut w = fixture(); w.draft.clear(); w.effects.clear(); w.output.clear(); w
}
#[test]
fn completion_transfers_output_and_retires_all_remaining_roots_before_frame() {
    let mut w = completed(); let mut l = Ledger::default();
    w.transfer_output().unwrap(); assert!(w.transfer_output().is_err()); w.begin_close();
    assert!(!w.terminal_is_empty()); assert_eq!(w.terminal_frame_release_bytes(), None);
    drain(&mut w, &mut l); assert!(w.terminal_is_empty());
    assert!(!l.released.contains_key(&Id::OutputBytes)); assert!(!l.released.contains_key(&Id::OutputFrame));
    assert_eq!(w.output[0].location, Location::Publication); assert_eq!(w.terminal_frame_release_bytes(), Some(13));
    assert_eq!(w.settle_frame(Grant { release: 12, ..funded() }, &mut l), Step::Pending);
    assert_eq!(w.settle_frame(funded(), &mut l), Step::Progress(Receipt { items: 1, released: 13, work: 1 }));
    assert_eq!(w.settle_frame(funded(), &mut l), Step::Complete);
    assert_eq!(l.released.len(), 4); assert_eq!(l.released.values().sum::<usize>(), 36);
}
#[test]
fn cancellation_retains_children_on_one_short_grants_and_returns_source_after_decoder() {
    let mut w = decoding(); let mut l = Ledger::default(); w.begin_close(); let q = w.quote().unwrap();
    for g in [Grant { items: 0, ..funded() }, Grant { release: q.release-1, ..funded() }, Grant { depth: q.depth-1, ..funded() }, Grant { work: 0, ..funded() }] {
        assert_eq!(w.close_step(g, &mut l, false), Step::Pending); assert!(l.released.is_empty()); assert!(!w.terminal_is_empty());
    }
    assert!(w.transfer_output().is_err()); let order = drain(&mut w, &mut l);
    assert!(order.iter().position(|x| *x==Id::DecoderFrame).unwrap() < order.iter().position(|x| *x==Id::DraftObjectsLease).unwrap());
    assert!(l.returned_leases.contains(&Id::DraftObjectsLease)); assert!(!l.released.contains_key(&Id::DraftObjectsLease)); assert!(w.terminal_is_empty());
    w.settle_frame(funded(), &mut l); assert_eq!(l.released.len(), 14); assert_eq!(l.released.values().sum::<usize>(), 195);
}
#[test]
fn failure_preserves_actual_receipt_and_resumes_without_duplicate_release() {
    let mut w = decoding(); let mut l = Ledger::default(); w.begin_close();
    assert_eq!(w.close_step(funded(), &mut l, true), Step::Refused(Receipt { items: 1, released: 17, work: 1 }));
    assert_eq!(l.released.get(&Id::DecoderPixels), Some(&17)); assert_eq!(w.selected().unwrap().id, Id::DecoderSource);
    assert_eq!(w.terminal_frame_release_bytes(), None); drain(&mut w, &mut l); w.settle_frame(funded(), &mut l);
    assert_eq!(l.released.len(), 14); assert_eq!(l.released.values().sum::<usize>(), 195);
}
#[test]
fn cancel_during_color_finishing_retires_color_and_partial_bundle() {
    let mut w = finishing(); let mut l = Ledger::default(); w.begin_close(); drain(&mut w, &mut l); w.settle_frame(funded(), &mut l);
    assert!(l.released.contains_key(&Id::ColorPixels)); assert!(l.released.contains_key(&Id::BundleBytes));
    assert_eq!(l.released.len(), 9); assert_eq!(l.released.values().sum::<usize>(), 139);
}
#[test]
fn no_terminal_frame_release_on_live_or_unstarted_export() {
    let mut w = fixture(); let mut l = Ledger::default(); assert!(!w.terminal_is_empty());
    assert_eq!(w.close_step(funded(), &mut l, false), Step::Pending); assert_eq!(w.settle_frame(funded(), &mut l), Step::Pending); assert!(l.released.is_empty());
}

#[test]
fn shared_objects_return_only_the_lease_when_external_owner_is_proven() {
    let mut w = decoding(); w.draft.retain(|a| a.id != Id::DraftObjectsBacking);
    let mut l = Ledger::default(); w.begin_close(); drain(&mut w, &mut l); w.settle_frame(funded(), &mut l);
    assert!(l.returned_leases.contains(&Id::DraftObjectsLease)); assert!(!l.released.contains_key(&Id::DraftObjectsBacking));
    assert_eq!(l.released.len(), 13); assert_eq!(l.released.values().sum::<usize>(), 148);
}

#[test]
fn inline_effect_failure_retires_unpublished_effects_before_frame() {
    let mut w = decoding(); w.bundle.clear(); w.effects = fixture().effects;
    let mut l = Ledger::default(); w.begin_close(); drain(&mut w, &mut l); w.settle_frame(funded(), &mut l);
    assert!(l.released.contains_key(&Id::EffectBytes)); assert!(!l.released.contains_key(&Id::BundleBytes));
    assert_eq!(l.released.len(), 14); assert_eq!(l.released.values().sum::<usize>(), 189);
}
#[test]
fn every_individual_root_blocks_frame_release() {
    for id in [Id::DraftRaster, Id::ColorInput, Id::BundleBytes, Id::EffectBytes, Id::OutputBytes, Id::Names, Id::Pages, Id::Sheet] {
        let mut w = fixture();
        for entries in [&mut w.draft, &mut w.color, &mut w.bundle, &mut w.effects, &mut w.output, &mut w.names, &mut w.pages, &mut w.sheet] {
            entries.retain(|entry| entry.id == id);
        }
        w.begin_close(); assert_eq!(w.terminal_frame_release_bytes(), None, "{id:?} must block frame release");
        let mut ledger = Ledger::default(); drain(&mut w, &mut ledger); assert_eq!(w.terminal_frame_release_bytes(), Some(13));
    }
}
