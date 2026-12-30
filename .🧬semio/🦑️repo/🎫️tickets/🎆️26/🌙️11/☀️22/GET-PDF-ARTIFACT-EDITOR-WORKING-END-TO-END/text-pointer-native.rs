use std::{cell::Cell, ops::Range};

const OBJECT_DOMAIN: u8 = 0;
const TEXT_DOMAIN: u8 = 1;
const GRIP_REACH: f64 = 10.0;
const CLICK_WINDOW_MS: u64 = 300;
const CLICK_SLOP: f64 = 3.0;
const DRAG_THRESHOLD: f64 = 3.0;

thread_local! { static HITS: Cell<usize> = const { Cell::new(0) }; }

#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
struct Caret { page: usize, offset: usize }

#[derive(Clone)]
struct TextSelection { anchor: Caret, focus: Caret, layers: String }
impl TextSelection {
    fn caret(at: Caret, layers: &str) -> Self { Self { anchor: at, focus: at, layers: layers.into() } }
    fn ordered(&self) -> (Caret, Caret) { (self.anchor.min(self.focus), self.anchor.max(self.focus)) }
    fn is_empty(&self) -> bool { self.anchor == self.focus }
}

struct TextGesture { selection: TextSelection, dragging: bool, arranged: [bool; 2], word: Option<(Caret,Caret)>, screen: [f64;2], doubled_ms: u64 }
impl TextGesture {
    fn encode(&self) -> String {
        format!("{} {} {} {} {} {}", self.dragging, self.arranged[0], self.arranged[1], self.selection.anchor.offset, self.selection.focus.offset, self.doubled_ms)
    }
    fn decode(encoded: &str) -> Option<Self> {
        let mut fields = encoded.split(' ');
        let dragging = fields.next()?.parse().ok()?;
        let arranged = [fields.next()?.parse().ok()?,fields.next()?.parse().ok()?];
        let anchor = Caret { page:0, offset:fields.next()?.parse().ok()? };
        let focus = Caret { page:0, offset:fields.next()?.parse().ok()? };
        Some(Self { selection:TextSelection {anchor,focus,layers:String::new()}, dragging, arranged,
            word:None, screen:[0.0,0.0], doubled_ms:fields.next()?.parse().ok()? })
    }
}

struct PdfSnapshot;
struct PageSheet { hit: Option<usize>, flags: [bool; 2] }
impl PageSheet {
    fn layout(&self) -> &Self { self }
    fn flags(&self) -> [bool;2] { self.flags }
}

struct Pointer {
    x:f64, y:f64, screen_x:f64, screen_y:f64, toggle_unused:bool,
    zoom:f64, button:f64, coarse:bool, held:bool, shift:bool, cancelled:bool,
}
impl Pointer {
    fn new(position:f64, cancelled:bool) -> Self {
        Self{x:position,y:position,screen_x:position,screen_y:position,toggle_unused:false,
             zoom:1.0,button:0.0,coarse:false,held:false,shift:false,cancelled}
    }
}
#[derive(Clone, Default)]
struct ViewState { gesture:String, layers:String }
#[derive(Default)]
struct PointerStep { view:Option<ViewState>, effects:Vec<u8> }
struct Text { chars:Vec<char> }
impl Text {
    fn word_at(&self, _: [f64;2]) -> Range<usize> { 2..7 }
    fn line_at(&self, _: [f64;2]) -> Range<usize> { 0..10 }
}
fn page_text(_: &PdfSnapshot,_: &PageSheet,_:usize,_:&str)->Text { Text {chars:vec!['a';10]} }
fn foot(_: &Text,index:usize)->Option<[f64;2]> { Some([index as f64,0.0]) }
fn caret_at(_: &PdfSnapshot,sheet:&PageSheet,_:&str,_:f64,_:f64)->Option<(Caret,Text)> {
    HITS.with(|hits| hits.set(hits.get()+1));
    sheet.hit.map(|offset| (Caret{page:0,offset},Text { chars:vec!['a';10] }))
}
fn selection_effect(_: &TextSelection)->u8 { 2 }
fn chosen(domain:u8,_:())->u8 { domain }
macro_rules! json { ($($invalid:tt)*) => { () }; }

fn view_with_drag(dragging:bool) -> ViewState {
    ViewState { gesture:TextGesture {
        selection:TextSelection { anchor:Caret {page:0,offset:2}, focus:Caret{page:0,offset:7}, layers:String::new() },
        dragging, arranged:[false,false], word:None, screen:[0.0,0.0], doubled_ms:0,
    }.encode(), layers:String::new() }
}
fn event(tool:&str, sheet:PageSheet, view:&ViewState, pointer:Pointer)->(PointerStep,usize) {
    HITS.with(|hits| hits.set(0));
    let step = text_pointer(&PdfSnapshot,&sheet,view,tool,&pointer,1_000);
    (step,HITS.with(Cell::get))
}
fn hit(offset:usize)->PageSheet { PageSheet{hit:Some(offset),flags:[false,false]} }

#[test]
fn no_gesture_or_already_settled_hover_skips_caret() {
    for view in [ViewState::default(),view_with_drag(false)] {
        let (step,cost)=event("canvasPointerMove",hit(9),&view,Pointer::new(20.0,false));
        assert!(step.view.is_none() && step.effects.is_empty());
        assert_eq!(cost,0);
    }
}
#[test]
fn cancelling_preserves_last_selection_without_a_hit() {
    let (step,cost)=event("canvasPointerUp",hit(9),&view_with_drag(true),Pointer::new(20.0,true));
    let held=TextGesture::decode(&step.view.unwrap().gesture).unwrap();
    assert!(!held.dragging);
    assert_eq!(held.selection.focus.offset,7);
    assert_eq!(step.effects,vec![2]);
    assert_eq!(cost,0);
}
#[test]
fn release_with_empty_sheet_clears_dragging() {
    let sheet=PageSheet{hit:None,flags:[false,false]};
    let (step,cost)=event("canvasPointerUp",sheet,&view_with_drag(true),Pointer::new(20.0,false));
    let held=TextGesture::decode(&step.view.expect("release settles").gesture).unwrap();
    assert!(!held.dragging);
    assert_eq!(held.selection.focus.offset,7);
    assert_eq!(step.effects,vec![2]);
    assert_eq!(cost,1);
}
#[test]
fn active_move_and_release_still_resolve_the_caret() {
    let view=view_with_drag(true);
    for (tool,dragging,effects) in [("canvasPointerMove",true,vec![]),("canvasPointerUp",false,vec![2])] {
        let (step,cost)=event(tool,hit(9),&view,Pointer::new(20.0,false));
        let held=TextGesture::decode(&step.view.unwrap().gesture).unwrap();
        assert_eq!(held.dragging,dragging);
        assert_eq!(held.selection.focus.offset,9);
        assert_eq!(step.effects,effects);
        assert_eq!(cost,1);
    }
}
