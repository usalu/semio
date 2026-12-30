use std::{cell::{Cell, RefCell}, collections::HashSet};

type PdfOp = String;
type PdfMutation = (usize, Vec<PdfOp>);
type Fault = String;
type Object = PageObject;

#[derive(Clone, Copy, PartialEq)]
enum ObjectKind { Text }

struct PageObject { kind: ObjectKind, id: String, end: usize, text: String, font: () }
struct Page { content: Vec<PdfOp> }
struct PdfSnapshot { pages: Vec<Page>, visited: RefCell<Vec<usize>>, arranged: Cell<usize>, painted: RefCell<Vec<usize>> }
struct FontMeasurements<'a>(&'a PdfSnapshot);
impl<'a> FontMeasurements<'a> { fn new(snapshot: &'a PdfSnapshot) -> Self { Self(snapshot) } }

struct Layers { hide: bool }
impl Layers {
    fn new(_: &PdfSnapshot, toggle: &str) -> Self { Self { hide: toggle == "hidden" } }
    fn hidden_operators(&self, _: &[PdfOp]) -> HashSet<usize> {
        if self.hide { [0].into() } else { HashSet::new() }
    }
    fn hides(&self, _: &PdfSnapshot, _: &Page, object: &PageObject, hidden: &HashSet<usize>) -> bool {
        hidden.contains(&object.end)
    }
}

fn object_page_index(id: &str) -> Option<usize> { id.strip_prefix('p')?.split_once(':')?.0.parse().ok() }
fn page_objects(snapshot: &PdfSnapshot, index: usize, page: &Page, fonts: &mut FontMeasurements<'_>) -> Vec<Object> {
    assert!(std::ptr::eq(snapshot, fonts.0));
    snapshot.visited.borrow_mut().push(index);
    page.content.iter().enumerate().map(|(end, text)| Object {
        kind: ObjectKind::Text, id: format!("p{index}:t{end}"), end, text: text.clone(), font: (),
    }).collect()
}
fn visible_objects(snapshot: &PdfSnapshot, toggled: &str) -> Vec<Object> {
    let layers = Layers::new(snapshot, toggled);
    let mut fonts = FontMeasurements::new(snapshot);
    snapshot.pages.iter().enumerate().flat_map(|(index, page)| {
        let hidden = layers.hidden_operators(&page.content);
        page_objects(snapshot, index, page, &mut fonts).into_iter().filter(|object| !layers.hides(snapshot, page, object, &hidden)).collect::<Vec<_>>()
    }).collect()
}
fn page_hits(_: usize, objects: [(&str, &str); 1], query: &str, _: bool) -> Vec<usize> {
    objects[0].1.match_indices(query).map(|(index, _)| index).collect()
}
struct PageLayout;
impl PageLayout { const COLUMN: Self = Self; }
struct PageSheet;
impl PageSheet {
    fn arranged(snapshot: &PdfSnapshot, _: PageLayout) -> Self {
        snapshot.arranged.set(snapshot.arranged.get() + 1);
        Self
    }
}
struct PaintedObject { id: String, displayed: bool }
struct Painted { objects: Vec<PaintedObject> }
fn painted_pages(snapshot: &PdfSnapshot, _: &PageSheet, pages: &[usize], _: &str) -> Vec<((), Painted)> {
    pages.iter().map(|&page| {
        snapshot.painted.borrow_mut().push(page);
        let objects = snapshot.pages[page].content.iter().enumerate().map(|(index, text)| PaintedObject {
            id: format!("p{page}:t{index}"), displayed: !text.starts_with("hidden "),
        }).collect();
        ((), Painted { objects })
    }).collect()
}
fn object_displayed(snapshot: &PdfSnapshot, id: &str) -> bool {
    let index = object_page_index(id).unwrap();
    let sheet = PageSheet::arranged(snapshot, PageLayout::COLUMN);
    painted_pages(snapshot, &sheet, &[index], "").pop().unwrap().1.objects.into_iter()
        .find(|object| object.id == id).is_none_or(|object| object.displayed)
}
fn fault(text: &str) -> Fault { text.into() }
fn font_for_edit(_: &PdfSnapshot, _: &mut Vec<PdfMutation>, _: &(), replacement: &str) -> Result<(), Fault> {
    if replacement.contains('!') { Err(fault("missing glyph")) } else { Ok(()) }
}
fn replace_shown_text(content: &mut [PdfOp], object: &Object, text: &str, _: ()) -> Result<(), Fault> {
    content[object.end] = text.into();
    Ok(())
}
fn set_content(_: &PdfSnapshot, index: usize, content: Vec<PdfOp>) -> PdfMutation { (index, content) }

#[derive(Default)]
pub struct Replacement { replaced: usize, hidden: usize, refused: usize, mutations: Vec<PdfMutation> }

include!(env!("PDF_REPLACEMENT_SOURCE"));

fn example() -> PdfSnapshot {
    PdfSnapshot {
        pages: (0..3).map(|_| Page { content: vec![" world".into()] }).collect(),
        visited: RefCell::new(Vec::new()),
        arranged: Cell::new(0),
        painted: RefCell::new(Vec::new()),
    }
}

#[test]
fn targeted_replace_measures_only_one_page() {
    let snapshot = example();
    let result = replace_text(&snapshot, Some(("p1:t0", 2)), "o", "0", true, Some("")).unwrap();
    assert_eq!((result.replaced, result.hidden, result.refused), (1, 0, 0));
    assert_eq!(result.mutations, vec![(1, vec![String::from(" w0rld")])]);
    assert_eq!(*snapshot.visited.borrow(), [1]);
}

#[test]
fn stale_and_hidden_hits_leave_no_mutations() {
    let snapshot = example();
    assert!(replace_text(&snapshot, Some(("p99:t0", 2)), "o", "0", true, Some("")).is_err());
    assert!(snapshot.visited.borrow().is_empty());
    assert!(replace_text(&snapshot, Some(("p1:t0", 2)), "o", "0", true, Some("hidden")).is_err());
    assert_eq!(*snapshot.visited.borrow(), [1]);
}

#[test]
fn replace_all_counts_hidden_hits_and_visits_each_page_once() {
    let snapshot = example();
    let result = replace_text(&snapshot, None, "o", "0", true, Some("hidden")).unwrap();
    assert_eq!((result.replaced, result.hidden, result.refused), (0, 3, 0));
    assert!(result.mutations.is_empty());
    assert_eq!(*snapshot.visited.borrow(), [0, 1, 2]);
}

#[test]
fn replace_all_reuses_the_layout_and_display_check() {
    let mut snapshot = example();
    snapshot.pages[0].content.push("hidden world".into());
    snapshot.pages[1].content = vec!["hello".into(), "world".into()];
    snapshot.pages[2].content = vec!["skip this text".into()];
    let result = replace_text(&snapshot, None, "o", "0", true, None).unwrap();
    assert_eq!((result.replaced, result.hidden, result.refused), (3, 0, 1));
    assert_eq!(snapshot.arranged.get(), 1);
    assert_eq!(*snapshot.painted.borrow(), [0, 1]);
}

#[test]
fn replace_all_keeps_completed_edits_when_a_later_page_refuses() {
    let mut snapshot = example();
    snapshot.pages[2].content[0] = " world!".into();
    let result = replace_text(&snapshot, None, "o", "0", true, None).unwrap();
    assert_eq!((result.replaced, result.hidden, result.refused), (2, 0, 1));
    assert_eq!(result.mutations, vec![(0, vec![String::from(" w0rld")]), (1, vec![String::from(" w0rld")])]);
}
