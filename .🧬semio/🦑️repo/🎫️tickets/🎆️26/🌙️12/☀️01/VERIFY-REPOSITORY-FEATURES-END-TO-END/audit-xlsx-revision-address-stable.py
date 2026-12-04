"""🧪 Compare stable address framing with production Rust and independent XML parsing."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from xml.dom import Node, minidom

ticket = Path(__file__).resolve().parent
tree = next(Path("✏️s").glob("**/📕️xlsx/**/🗣️vocabulary/🧭️revision/🦀️.rs")).read_text()
start = tree.rfind("#[derive",0,tree.index("pub struct RevisionHashStream"))
end = len(tree)
actual = tree[start:end]
header = """
#[derive(Clone, Debug)] struct Attr { name: String, value: String }
#[derive(Clone, Debug)] pub enum XmlNode {
 Element { name: String, attrs: Vec<Attr>, children: Vec<XmlNode> }, Text { text: String },
 CData { text: String }, Comment { text: String }, ProcessingInstruction { target: String, data: String },
}
"""
for module, file in [
    ("stable","xlsx-revision-stable-handle-stage.rs"),
    ("address","xlsx-revision-address-stable-stage.rs"),
    ("pinned","xlsx-revision-pinned-source-stage.rs"),
    ("pages","xlsx-revision-frame-pages-stage.rs"),
]:
    header += f'#[path = "{(ticket/file).resolve().as_posix()}"] mod {module};\n'

def length(n):
    return n.to_bytes(8,"little")

def field(text):
    value=text.encode()
    return length(len(value))+value

def framing(node):
    if node.nodeType == Node.ELEMENT_NODE:
        attrs = list(node.attributes.items())
        return b"\x00"+field(node.tagName)+length(len(attrs))+b"".join(field(k)+field(v) for k,v in attrs)+length(len(node.childNodes))
    if node.nodeType == Node.PROCESSING_INSTRUCTION_NODE:
        return field(node.target)+field(node.data)
    return field(node.data)

def full(node):
    return framing(node)+b"".join(full(child) for child in node.childNodes)

def revision(root,path):
    stream = bytearray()
    for index in path:
        stream.extend(framing(root))
        stream.extend(length(index))
        stream.extend(b"".join(framing(child) for child in root.childNodes))
        root=root.childNodes[index]
    stream.extend(full(root))
    hash = 0xcbf29ce484222325
    for byte in stream:
        hash=((hash^byte)*0x100000001b3)&((1<<64)-1)
    return f"{hash:016x}"

def string(value):
    return json.dumps(value,ensure_ascii=False)

def node(element):
    if element.nodeType == Node.ELEMENT_NODE:
        attrs=", ".join(f"Attr {{ name: {string(k)}.into(), value: {string(v)}.into() }}" for k,v in element.attributes.items())
        children=", ".join(node(child) for child in element.childNodes)
        return f"XmlNode::Element {{ name: {string(element.tagName)}.into(), attrs: vec![{attrs}], children: vec![{children}] }}"
    if element.nodeType == Node.PROCESSING_INSTRUCTION_NODE:
        return f"XmlNode::ProcessingInstruction {{ target: {string(element.target)}.into(), data: {string(element.data)}.into() }}"
    kind={Node.TEXT_NODE:"Text",Node.CDATA_SECTION_NODE:"CData",Node.COMMENT_NODE:"Comment"}[element.nodeType]
    return f"XmlNode::{kind} {{ text: {string(element.data)}.into() }}"

fixture = json.loads((ticket/"xlsx-revision-address-stable-cases.json").read_text())
cases = []
for case in fixture:
    root = minidom.parseString(case["xml"]).documentElement
    for path in case["paths"]:
        cases.append(f'check(&{node(root)}, &{path}, Some("{revision(root,path)}"));')
law = r'''
#[cfg(test)]
mod tests {
use super::*;
use std::sync::Arc;
use stable::StableRevisionStatus as S;

struct Arena { nodes: Vec<XmlNode>, children: Vec<Vec<usize>> }
impl Arena {
    fn new(root: &XmlNode) -> Self {
        let mut out=Self { nodes: vec![], children: vec![] };
        out.add(root);
        out
    }

    fn add(&mut self, node: &XmlNode) -> usize {
        let id=self.nodes.len();
        let header=match node {
            XmlNode::Element {name,attrs,..} => XmlNode::Element {name:name.clone(),attrs:attrs.clone(),children:vec![]},
            _ => node.clone(),
        };
        self.nodes.push(header);
        self.children.push(vec![]);
        if let XmlNode::Element { children,.. }=node {
            for child in children {
                let child=self.add(child);
                self.children[id].push(child);
            }
        }
        id
    }
}
impl XmlRevisionView for Arena {
    type Node=usize;
    fn root(&self)->usize { 0 }
    fn header(&self,n:usize)->(&XmlNode,Option<usize>) {
        (&self.nodes[n], matches!(self.nodes[n],XmlNode::Element {..}).then(||self.children[n].len()))
    }
    fn child(&self,n:usize,i:usize)->Option<usize> {self.children.get(n)?.get(i).copied()}
}
impl stable::StableRevisionView for Arena {}


fn check_pinned(root: &XmlNode, path: &[usize], expected: RevisionHashStream) -> usize {
    check_pinned_seeded(root, path, RevisionHashStream::default(), expected)
}

fn check_pinned_seeded(root: &XmlNode, path: &[usize], seed: RevisionHashStream, expected: RevisionHashStream) -> usize {
    use std::{future::Future, sync::Mutex, task::{Context,Poll,Waker}};
    struct Snapshot { root: XmlNode }
    fn select(snapshot: &Arc<Snapshot>) -> Option<&XmlNode> { Some(&snapshot.root) }
    fn requires_send<T: Send>(_: &T) {}
    let snapshot=Arc::new(Snapshot { root: root.clone() });
    let path: Arc<[usize]>=Arc::from(path);
    let permit=Arc::new(Mutex::new(pinned::RevisionPollTurn::default()));
    let mut revision=Box::pin(pinned::poll_original_revision_seeded_guarded(Arc::clone(&snapshot),select,Arc::clone(&path),seed,Arc::clone(&permit), |_| true));
    requires_send(&revision);
    let mut cx=Context::from_waker(Waker::noop());
    let (mut allocated,mut released,mut pages)=(0,0,0);
    for _ in 0..1_000_000 {
        assert!(revision.as_mut().poll(&mut cx).is_pending());
        assert_eq!(permit.lock().unwrap().work,0);
        {
            let mut turn=permit.lock().unwrap();
            turn.funded=true;
            turn.copy_bytes=usize::MAX;
            turn.capacity_bytes=usize::MAX;
            turn.release_bytes=usize::MAX;
        }
        let result=revision.as_mut().poll(&mut cx);
        assert!(permit.lock().unwrap().work<=1);
        {
            let turn=permit.lock().unwrap();
            assert!(!turn.funded);
            allocated+=turn.reserved;
            released+=turn.released;
            pages+=usize::from(turn.reserved>0);
        }
        if let Poll::Ready((actual_snapshot,actual_path,actual))=result {
            assert!(Arc::ptr_eq(&snapshot,&actual_snapshot));
            assert!(Arc::ptr_eq(&path,&actual_path));
            assert_eq!(actual.unwrap(),expected);
            assert_eq!(allocated,released);
            return pages;
        }
    }
    panic!("pinned borrowed revision did not finish")
}

fn check(root: &XmlNode, path: &[usize], expected: Option<&str>) {
    let source=Arc::new(Arena::new(root));
    let arena_alias=Arc::downgrade(&source);
    let mut before=RevisionHashStream::default();
    let mut cold=RevisionAddressCursor::default();
    let mut old_frames=vec![RevisionTreeFrame::default();source.nodes.len()+1];
    loop {
        if cold.advance(&mut before,root,path,&mut old_frames,usize::MAX).unwrap().1==RevisionTreeStatus::Complete { break; }
    }
    if let Some(expected)=expected {
        assert_eq!(before.revision(),expected);
        assert!(before.matches_revision(expected));
        assert!(!before.matches_revision(&expected[1..]));
        let mut tampered = expected.as_bytes().to_vec();
        tampered[15] = if tampered[15] == b'0' { b'1' } else { b'0' };
        assert!(!before.matches_revision(std::str::from_utf8(&tampered).unwrap()));
    }
    let mut borrowed = RevisionHashStream::default();
    borrowed.append_address_in(&MaterializedRevisionView::new(root), path).unwrap();
    assert_eq!(borrowed, before);
    check_pinned(root,path,before);
    let mut staged=address::StableRevisionAddressCursor::new(source,Arc::from(path));
    let mut hash=RevisionHashStream::default();
    let mut frames=vec![];
    let mut finished=false;
    for _ in 0..1_000_000 {
        let saved=hash;
        assert_eq!(staged.advance(&mut hash,&mut frames,0).unwrap(),(0,S::Progress));
        assert_eq!(saved,hash);
        let (work,status)=staged.advance(&mut hash,&mut frames,1).unwrap();
        assert!(work<=1);
        match status {
            S::Progress => assert_eq!(work,1),
            S::NeedFrames(count) => {
                assert_eq!(work,0);
                assert_eq!(saved,hash);
                frames.resize(count,None);
            }
            S::Complete => { finished=true; break; }
        }
    }
    assert!(finished && frames.iter().all(Option::is_none));
    assert_eq!(hash,before);
    assert_eq!(staged.advance(&mut hash,&mut frames,1).unwrap(),(0,S::Complete));
    assert!(arena_alias.upgrade().is_some());
}

#[test]
fn neutral_target_addresses_match_independent_framing() { CASES }

#[test]
fn depth_300_and_malformed_targets_preserve_the_same_result() {
    let mut root=XmlNode::Text{text:"Ä".into()};
    for _ in 0..300 {
        root=XmlNode::Element{name:"x".into(),attrs:vec![],children:vec![root,XmlNode::Comment{text:"neighbour".into()}]};
    }
    check(&root,&vec![0;300],None);
    check(&root,&[],None);
    struct Counting<'a> { view: MaterializedRevisionView<'a>, child_reads: std::cell::Cell<usize> }
    impl<'a> XmlRevisionView for Counting<'a> {
        type Node = &'a XmlNode;
        fn root(&self) -> Self::Node { self.view.root() }
        fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) { self.view.header(node) }
        fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> {
            self.child_reads.set(self.child_reads.get() + 1);
            self.view.child(node, index)
        }
    }
    for path in [vec![0;300], Vec::new()] {
        let view = Counting { view: MaterializedRevisionView::new(&root), child_reads: std::cell::Cell::new(0) };
        let mut canonical = RevisionHashStream::default();
        canonical.append_address_in(&view, &path).unwrap();
        assert_eq!(view.child_reads.get(), 600);
        view.child_reads.set(0);
        let mut reference = RevisionHashStream::default();
        let mut frames = vec![RevisionTreeFrame::default(); 301];
        assert_eq!(RevisionAddressCursor::default().advance_in(&mut reference, &view, &path, &mut frames, usize::MAX).unwrap().1, RevisionTreeStatus::Complete);
        assert_eq!(reference, canonical);
        assert!(view.child_reads.get() > 45_000);
    }
    let mut malformed = RevisionHashStream::default();
    assert_eq!(malformed.append_address_in(&MaterializedRevisionView::new(&root), &[99]), Err("revision address child is missing"));
    assert_eq!(malformed, RevisionHashStream::default());
    let mut invalid=address::StableRevisionAddressCursor::new(Arc::new(Arena::new(&root)),Arc::from([99]));
    let mut hash=RevisionHashStream::default();
    assert_eq!(invalid.advance(&mut hash,&mut [],1).unwrap(),(1,S::Progress));
    assert_eq!(invalid.advance(&mut hash,&mut [],1),Err("revision address child is missing"));
    assert_eq!(hash,RevisionHashStream::default());
}

#[test]
fn cancellation_retires_each_frame_before_original_source_aliases() {
    use address::RevisionAddressRetirement as R;
    let mut root=XmlNode::Text{text:"Ä".into()};
    for _ in 0..5 { root=XmlNode::Element{name:"x".into(),attrs:vec![],children:vec![root]}; }
    let source=Arc::new(Arena::new(&root));
    let path: Arc<[usize]>=Arc::from([0,0]);
    let mut observed_nested=false;
    for cut in 0..300 {
        let mut cursor=address::StableRevisionAddressCursor::new(Arc::clone(&source),Arc::clone(&path));
        let mut hash=RevisionHashStream::default();
        let mut frames=vec![];
        let mut paid=0;
        while paid<cut {
            let (work,status)=cursor.advance(&mut hash,&mut frames,1).unwrap();
            paid+=work;
            match status {
                S::NeedFrames(count)=>frames.resize(count,None),
                S::Complete=>break,
                S::Progress=>{}
            }
        }
        let count=frames.iter().filter(|frame|frame.is_some()).count();
        observed_nested|=count>=2;
        let saved=hash;
        cursor.begin_close();
        assert_eq!(cursor.advance(&mut hash,&mut frames,1),Err("revision address is closing"));
        assert_eq!(hash,saved);
        let mut output=None;
        for remaining in (1..=count).rev() {
            let quote=cursor.next_close_bytes(&frames).unwrap().unwrap();
            assert_eq!(cursor.close_one(&mut frames,1,quote-1,&mut output).unwrap(),(0,0));
            assert_eq!(frames.iter().filter(|f|f.is_some()).count(),remaining);
            assert_eq!(cursor.close_one(&mut frames,1,quote,&mut output).unwrap(),(1,quote));
            assert_eq!(frames.iter().filter(|f|f.is_some()).count(),remaining-1);
            assert!(output.is_none());
        }
        let quote=cursor.next_close_bytes(&frames).unwrap().unwrap();
        assert_eq!(cursor.close_one(&mut frames,0,quote,&mut output).unwrap(),(0,0));
        assert_eq!(cursor.close_one(&mut frames,1,quote,&mut output).unwrap(),(1,quote));
        assert!(matches!(output.as_ref(),Some(R::Path(arc)) if Arc::ptr_eq(&path,arc)));
        let quote=cursor.next_close_bytes(&frames).unwrap().unwrap();
        assert_eq!(cursor.close_one(&mut frames,1,quote,&mut output).unwrap(),(0,0));
        assert!(matches!(output.take(),Some(R::Path(arc)) if Arc::ptr_eq(&path,&arc)));
        assert_eq!(cursor.close_one(&mut frames,1,quote,&mut output).unwrap(),(1,quote));
        assert!(matches!(output.take(),Some(R::Source(arc)) if Arc::ptr_eq(&source,&arc)));
        assert_eq!(cursor.next_close_bytes(&frames).unwrap(),None);
        assert_eq!(cursor.close_one(&mut frames,1,usize::MAX,&mut output).unwrap(),(0,0));
        assert_eq!((Arc::strong_count(&source),Arc::strong_count(&path)),(1,1));
    }
    assert!(observed_nested);
}

#[test]
fn original_revision_preserves_seed_for_shared_suffix() {
    let root = XmlNode::Element { name: "worksheet".into(), attrs: vec![], children: vec![
        XmlNode::Element { name: "sheetData".into(), attrs: vec![], children: vec![
            XmlNode::Text { text: "value".into() },
        ]},
    ]};
    let mut seed = RevisionHashStream::default();
    seed.advance(b"preexisting stream", usize::MAX);
    let mut expected = seed;
    let mut frames = [RevisionTreeFrame::default(); 4];
    assert_eq!(RevisionAddressCursor::default().advance(&mut expected, &root, &[0], &mut frames, usize::MAX).unwrap().1, RevisionTreeStatus::Complete);
    check_pinned_seeded(&root, &[0], seed, expected);
    let suffix = XmlNode::Text { text: "shared string suffix".into() };
    let mut final_stream = expected;
    RevisionNodeHeaderCursor::default().advance(&mut final_stream, &suffix, usize::MAX).unwrap();
    let suffix_bytes = b"shared string suffix";
    let mut bytes = (suffix_bytes.len() as u64).to_le_bytes().to_vec();
    bytes.extend_from_slice(suffix_bytes);
    let independent = bytes.iter().fold(expected.hash_value(), |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3));
    assert_eq!(final_stream.hash_value(), independent);
    assert_ne!(expected, final_stream);
}

struct RevisionAllocationProbe;

thread_local! {
    static REFUSE_PAGE_BYTES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[global_allocator]
static ALLOCATOR: RevisionAllocationProbe = RevisionAllocationProbe;

unsafe impl std::alloc::GlobalAlloc for RevisionAllocationProbe {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        if REFUSE_PAGE_BYTES.try_with(|size| layout.size() == size.get() && size.replace(0) != 0).unwrap_or(false) {
            return std::ptr::null_mut();
        }
        unsafe { std::alloc::GlobalAlloc::alloc(&std::alloc::System, layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: std::alloc::Layout) {
        unsafe { std::alloc::GlobalAlloc::dealloc(&std::alloc::System, pointer, layout) }
    }
}

impl stable::StableRevisionView for MaterializedRevisionView<'_> {}

#[test]
fn materialized_view_and_path_can_remain_borrowed() {
    use address::RevisionAddressRetirement as R;
    let root = XmlNode::Element { name: "sheetData".into(), attrs: vec![], children: vec![
        XmlNode::Text { text: "value".into() },
    ]};
    let path: &[usize] = &[0];
    let mut expected = RevisionHashStream::default();
    let mut cold_frames = [RevisionTreeFrame::default(); 2];
    let _ = RevisionAddressCursor::default().advance(&mut expected, &root, path, &mut cold_frames, usize::MAX).unwrap();
    let view = MaterializedRevisionView::new(&root);
    let mut cursor = address::StableRevisionAddressCursor::new(&view, path);
    let mut actual = RevisionHashStream::default();
    let mut frames = [None; 2];
    loop {
        match cursor.advance(&mut actual, &mut frames, 1).unwrap().1 {
            S::Progress => {}
            S::Complete => break,
            S::NeedFrames(_) => panic!("two frames cover this fixture"),
        }
    }
    assert_eq!(actual, expected);
    cursor.begin_close();
    let mut retired = None;
    let quote = cursor.next_close_bytes(&frames).unwrap().unwrap();
    assert_eq!(cursor.close_one(&mut frames, 1, quote, &mut retired), Ok((1, quote)));
    assert!(matches!(retired.take(), Some(R::Path(original)) if std::ptr::eq(original, path)));
    let quote = cursor.next_close_bytes(&frames).unwrap().unwrap();
    assert_eq!(cursor.close_one(&mut frames, 1, quote, &mut retired), Ok((1, quote)));
    assert!(matches!(retired, Some(R::Source(original)) if std::ptr::eq(original, &view)));
}

#[test]
fn forward_frame_writes_wait_for_the_exact_copy_grant() {
    use std::{future::Future, sync::Mutex, task::{Context, Poll, Waker}};
    let mut node = XmlNode::Text { text: "leaf".into() };
    for _ in 0..22 {
        node = XmlNode::Element { name: "child".into(), attrs: vec![], children: vec![node] };
    }
    let snapshot = Arc::new(node);
    let path: Arc<[usize]> = Arc::from([]);
    let turns = Arc::new(Mutex::new(pinned::RevisionPollTurn::default()));
    let mut future = Box::pin(pinned::poll_original_revision_guarded(Arc::clone(&snapshot),
        |source: &Arc<XmlNode>| Some(source.as_ref()), Arc::clone(&path), Arc::clone(&turns), |_| true));
    let mut context = Context::from_waker(Waker::noop());
    let mut frame_quotes = 0;
    let (mut allocated, mut released) = (0, 0);
    for _ in 0..20_000 {
        turns.lock().unwrap().funded = true;
        assert!(future.as_mut().poll(&mut context).is_pending());
        let (work, quote, capacity, release) = {
            let turn = turns.lock().unwrap();
            assert_eq!((turn.copied, turn.reserved, turn.released), (0, 0, 0));
            (turn.work, turn.copy_required, turn.capacity_required, turn.release_required)
        };
        if quote == 0 { continue; }
        {
            let mut grant = turns.lock().unwrap();
            assert_eq!(work, 0);
            grant.funded = true;
            grant.copy_bytes = quote - 1;
            grant.capacity_bytes = capacity;
            grant.release_bytes = release;
        }
        assert!(future.as_mut().poll(&mut context).is_pending());
        {
            let mut turn = turns.lock().unwrap();
            assert_eq!((turn.work, turn.copied, turn.copy_required, turn.capacity_required, turn.release_required), (0, 0, quote, capacity, release));
            turn.funded = true;
            turn.copy_bytes = quote;
            turn.capacity_bytes = capacity;
            turn.release_bytes = release;
        }
        let status = future.as_mut().poll(&mut context);
        {
            let turn = turns.lock().unwrap();
            assert_eq!((turn.work, turn.copied, turn.reserved, turn.released), (1, quote, capacity, release));
            if capacity == 0 && release == 0 { frame_quotes += 1; }
            allocated += turn.reserved;
            released += turn.released;
        }
        if let Poll::Ready((actual, actual_path, value)) = status {
            assert!(Arc::ptr_eq(&snapshot, &actual) && Arc::ptr_eq(&path, &actual_path));
            assert!(value.is_ok());
            assert!(frame_quotes > 100 && allocated > 0);
            assert_eq!(released, allocated);
            return;
        }
    }
    panic!("quoted revision did not complete");
}

#[test]
fn refused_page_birth_returns_the_original_after_draining_older_pages() {
    use std::{future::Future, sync::Mutex, task::{Context, Poll, Waker}};
    let mut node = XmlNode::Text { text: "leaf".into() };
    for _ in 0..40 {
        node = XmlNode::Element { name: "child".into(), attrs: vec![], children: vec![node] };
    }
    let snapshot = Arc::new(node);
    let path: Arc<[usize]> = Arc::from([]);
    let turns = Arc::new(Mutex::new(pinned::RevisionPollTurn::default()));
    let mut future = Box::pin(pinned::poll_original_revision_guarded(Arc::clone(&snapshot),
        |source: &Arc<XmlNode>| Some(source.as_ref()), Arc::clone(&path), Arc::clone(&turns), |_| true));
    let mut context = Context::from_waker(Waker::noop());
    let (mut allocated, mut released, mut refused) = (0, 0, false);
    for _ in 0..20_000 {
        {
            let mut turn = turns.lock().unwrap();
            let requested = turn.capacity_required;
            if allocated > 0 && requested > 0 && !refused {
                REFUSE_PAGE_BYTES.with(|size| size.set(requested));
            }
            turn.funded = true;
            turn.copy_bytes = usize::MAX;
            turn.capacity_bytes = usize::MAX;
            turn.release_bytes = usize::MAX;
        }
        let status = future.as_mut().poll(&mut context);
        {
            let turn = turns.lock().unwrap();
            if let Some(bytes) = turn.page_allocation {
                assert_eq!(turn.work, 1);
                assert_eq!(turn.reserved, bytes);
                if bytes == 0 {
                    assert_eq!(turn.copied, 0);
                    assert!(allocated > 0 && !refused);
                    assert_eq!(REFUSE_PAGE_BYTES.with(std::cell::Cell::get), 0);
                    refused = true;
                }
            }
            allocated += turn.reserved;
            released += turn.released;
        }
        if let Poll::Ready((actual, actual_path, value)) = status {
            assert!(Arc::ptr_eq(&snapshot, &actual) && Arc::ptr_eq(&path, &actual_path));
            assert_eq!(value, Err("revision frame page allocation refused"));
            assert!(refused && allocated > 0);
            assert_eq!(released, allocated);
            return;
        }
    }
    panic!("revision did not retire after page birth refusal");
}

#[test]
fn original_revision_accepts_an_inline_worksheet_path() {
    use std::{future::Future, sync::Mutex, task::{Context, Poll, Waker}};
    let original = Arc::new(XmlNode::Element { name: "worksheet".into(), attrs: vec![], children: vec![
        XmlNode::Text { text: "sheet data".into() },
    ]});
    let path = [0usize];
    let mut expected = RevisionHashStream::default();
    expected.append_address_in(&MaterializedRevisionView::new(&original), &path).unwrap();
    let turns = Arc::new(Mutex::new(pinned::RevisionPollTurn::default()));
    let mut future = Box::pin(pinned::poll_original_revision_seeded_guarded(Arc::clone(&original),
        |source: &Arc<XmlNode>| Some(source.as_ref()), path, RevisionHashStream::default(),
        Arc::clone(&turns), |_| true));
    let mut cx = Context::from_waker(Waker::noop());
    for _ in 0..400 {
        {
            let mut grant = turns.lock().unwrap();
            grant.funded = true;
            grant.copy_bytes = usize::MAX;
            grant.capacity_bytes = usize::MAX;
            grant.release_bytes = usize::MAX;
        }
        if let Poll::Ready((same, selected, value)) = future.as_mut().poll(&mut cx) {
            assert!(Arc::ptr_eq(&same, &original));
            assert_eq!(selected, path);
            assert_eq!(value, Ok(expected));
            assert_eq!(turns.lock().unwrap().copied, std::mem::size_of::<(Arc<XmlNode>, [usize; 1], Result<RevisionHashStream, &str>)>());
            return;
        }
    }
    panic!("inline worksheet revision did not complete");
}

#[test]
fn pinned_startup_and_early_refusal_require_paid_turns() {
    use std::{future::Future, sync::{Mutex, atomic::{AtomicUsize, Ordering}}, task::{Context, Poll, Waker}};
    for (valid, cancel, expected, reads) in [(true, false, "revision root missing", 1), (false, false, "revision source authority changed", 0), (true, true, "revision cancelled", 0)] {
        let snapshot = Arc::new(XmlNode::Text { text: "original".into() });
        let path: Arc<[usize]> = Arc::from([]);
        let turns = Arc::new(Mutex::new(pinned::RevisionPollTurn::default()));
        let reads_before = AtomicUsize::new(0);
        let guards_before = AtomicUsize::new(0);
        let mut future = Box::pin(pinned::poll_original_revision_guarded(Arc::clone(&snapshot),
            |_: &Arc<XmlNode>| { reads_before.fetch_add(1, Ordering::SeqCst); None },
            Arc::clone(&path), Arc::clone(&turns),
            |_: &Arc<XmlNode>| { guards_before.fetch_add(1, Ordering::SeqCst); valid }));
        let mut context = Context::from_waker(Waker::noop());
        turns.lock().unwrap().cancel = cancel;
        assert!(future.as_mut().poll(&mut context).is_pending());
        assert_eq!(guards_before.load(Ordering::SeqCst), 0);
        turns.lock().unwrap().funded = true;
        assert!(future.as_mut().poll(&mut context).is_pending());
        let birth = turns.lock().unwrap().copy_required;
        assert!(birth > 0);
        assert_eq!((guards_before.load(Ordering::SeqCst), reads_before.load(Ordering::SeqCst)), (0, 0));
        {
            let mut grant = turns.lock().unwrap();
            grant.funded = true;
            grant.copy_bytes = birth;
        }
        assert!(future.as_mut().poll(&mut context).is_pending());
        assert_eq!(reads_before.load(Ordering::SeqCst), reads);
        assert_eq!(guards_before.load(Ordering::SeqCst), usize::from(!cancel));
        {
            let mut receipt = turns.lock().unwrap();
            assert_eq!((receipt.work, receipt.copied, receipt.reserved, receipt.released), (1, birth, 0, 0));
            receipt.funded = true;
        }
        assert!(future.as_mut().poll(&mut context).is_pending());
        {
            let mut grant = turns.lock().unwrap();
            assert_eq!((grant.work, grant.copied), (0, 0));
            assert!(grant.copy_required > 0);
            grant.funded = true;
            grant.copy_bytes = grant.copy_required;
        }
        let Poll::Ready((actual, actual_path, result)) = future.as_mut().poll(&mut context) else { panic!("paid refusal handoff must finish") };
        assert!(Arc::ptr_eq(&snapshot, &actual) && Arc::ptr_eq(&path, &actual_path));
        assert_eq!(result, Err(expected));
        let receipt = turns.lock().unwrap();
        assert_eq!(receipt.work, 1);
        assert_eq!(receipt.copied, receipt.copy_required);
    }
}

#[test]
fn pinned_close_returns_original_source_after_funded_cleanup() {
    use std::{future::Future, sync::{Mutex, atomic::{AtomicBool, Ordering}}, task::{Context,Poll,Waker}};
    fn select(snapshot: &Arc<XmlNode>) -> Option<&XmlNode> { Some(snapshot) }
    let mut root=XmlNode::Text{text:"Ä".into()};
    for _ in 0..5 { root=XmlNode::Element{name:"x".into(),attrs:vec![],children:vec![root]}; }
    let snapshot=Arc::new(root);
    let path: Arc<[usize]>=Arc::from([0,0]);
    for cut in [0,1,25,100,180,240] {
        for cancel in [false,true] {
            let permits=Arc::new(Mutex::new(pinned::RevisionPollTurn::default()));
            let current=Arc::new(AtomicBool::new(true));
            let original=Arc::clone(&current);
            let mut work=Box::pin(pinned::poll_original_revision_guarded(
                Arc::clone(&snapshot),select,Arc::clone(&path),Arc::clone(&permits),
                move |_| original.load(Ordering::Acquire),
            ));
            let mut cx=Context::from_waker(Waker::noop());
            assert!(work.as_mut().poll(&mut cx).is_pending());
            let mut reserved=0;
            for _ in 0..cut {
                {
                    let mut turn=permits.lock().unwrap();
                    turn.funded=true;
                    if turn.capacity_required>0 {
                        turn.capacity_bytes=turn.capacity_required;
                        turn.copy_bytes=turn.copy_required;
                    }
                }
                assert!(work.as_mut().poll(&mut cx).is_pending());
                reserved+=permits.lock().unwrap().reserved;
            }
            if cancel { permits.lock().unwrap().cancel=true; }
            else { current.store(false,Ordering::Release); }
            let mut released=0;
            let mut returned=false;
            for _ in 0..32 {
                permits.lock().unwrap().funded=true;
                assert!(work.as_mut().poll(&mut cx).is_pending());
                let (copy,release)={
                    let mut turn=permits.lock().unwrap();
                    assert_eq!((turn.work,turn.copied,turn.released),(0,0,0));
                    let quote=(turn.copy_required,turn.release_required);
                    assert!(quote.0>0 || quote.1>0);
                    turn.funded=true;
                    turn.copy_bytes=quote.0;
                    turn.release_bytes=quote.1;
                    quote
                };
                let result=work.as_mut().poll(&mut cx);
                let turn=permits.lock().unwrap();
                assert_eq!((turn.work,turn.copied,turn.released),(1,copy,release));
                released+=release;
                if let Poll::Ready((actual_snapshot,actual_path,value))=result {
                    assert!(Arc::ptr_eq(&snapshot,&actual_snapshot));
                    assert!(Arc::ptr_eq(&path,&actual_path));
                    assert_eq!(value,Err(if cancel { "revision cancelled" } else { "revision source authority changed" }));
                    assert_eq!(released,reserved);
                    returned=true;
                    break;
                }
            }
            assert!(returned);
            assert_eq!((Arc::strong_count(&snapshot),Arc::strong_count(&path)),(1,1));
        }
    }
}

#[test]
fn segmented_frames_grow_and_retire_without_reallocating_the_stack() {
    let mut root=XmlNode::Text{text:"Ä".into()};
    for _ in 0..300 { root=XmlNode::Element{name:"x".into(),attrs:vec![],children:vec![root]}; }
    let source=Arc::new(Arena::new(&root));
    let mut before=RevisionHashStream::default();
    let mut cold=RevisionAddressCursor::default();
    let mut old_frames=vec![RevisionTreeFrame::default();source.nodes.len()+1];
    loop {
        if cold.advance(&mut before,&root,&[],&mut old_frames,usize::MAX).unwrap().1==RevisionTreeStatus::Complete { break; }
    }

    assert!(check_pinned(&root,&[],before)>=19);
    let mut unused=pages::SegmentedRevisionFrames::<usize>::default();
    let (copy,capacity)=(unused.reserve_copy_bytes(),unused.next_capacity_bytes());
    let mut allocation = None;
    assert_eq!(unused.reserve_page(copy,capacity,&mut allocation),Ok((copy,capacity)));
    assert_eq!(allocation,Some(capacity));
    assert_eq!(unused.next_release_bytes(),0);
    unused.begin_close();
    assert_eq!(unused.next_release_bytes(),capacity);
    assert_eq!(unused.release_page(unused.release_copy_bytes(),capacity),(unused.release_copy_bytes(),capacity));
    assert!(unused.is_retired());

    for cutoff in [None,Some(0),Some(100),Some(3000)] {
        let path: Arc<[usize]>=Arc::from([]);
        let mut cursor=address::StableRevisionAddressCursor::new(Arc::clone(&source),Arc::clone(&path));
        let mut frames=pages::SegmentedRevisionFrames::default();
        let mut hash=RevisionHashStream::default();
        let mut allocated=0;
        let mut released=0;
        let mut pages=0;
        let mut turns=0;
        let complete=loop {
            if let Some(cutoff)=cutoff { if turns>=cutoff { break false; } }
            turns+=1;
            assert!(turns<100_000);
            let release=frames.next_release_bytes();
            if release>0 {
                let copy=frames.release_copy_bytes();
                assert_eq!(frames.release_page(copy-1,release),(0,0));
                assert_eq!(frames.release_page(copy,release-1),(0,0));
                assert_eq!(frames.release_page(copy,release),(copy,release));
                released+=release;
                continue;
            }
            let (work,status)=cursor.advance(&mut hash,&mut frames,1).unwrap();
            assert!(work<=1);
            match status {
                S::NeedFrames(_) => {
                    let bytes=frames.next_capacity_bytes();
                    let copy=frames.reserve_copy_bytes();
                    assert!(bytes>0 && copy>0);
                    let mut allocation = None;
                    assert_eq!(frames.reserve_page(copy,bytes-1,&mut allocation),Ok((0,0)));
                    assert_eq!(frames.reserve_page(copy-1,bytes,&mut allocation),Ok((0,0)));
                    assert_eq!(allocation,None);
                    assert_eq!(frames.reserve_page(copy,bytes,&mut allocation),Ok((copy,bytes)));
                    assert_eq!(allocation,Some(bytes));
                    allocated+=bytes;
                    pages+=1;
                }
                S::Progress => {}
                S::Complete => break true,
            }
        };
        if cutoff.is_none() {
            assert!(complete);
            assert_eq!(hash,before);
            assert!(pages>=19);
        }
        let saved=hash;
        cursor.begin_close();
        frames.begin_close();
        assert_eq!(frames.next_capacity_bytes(),0);
        let mut returned=0;
        loop {
            let release=frames.next_release_bytes();
            if release>0 {
                let copy=frames.release_copy_bytes();
                assert_eq!(frames.release_page(copy,release),(copy,release));
                released+=release;
                continue;
            }
            let Some(copy)=cursor.next_close_bytes(&frames).unwrap() else { break; };
            let mut output=None;
            assert_eq!(cursor.close_one(&mut frames,1,copy,&mut output).unwrap(),(1,copy));
            if let Some(alias)=output.take() {
                assert!(frames.is_retired());
                match alias {
                    address::RevisionAddressRetirement::Path(actual)=>assert!(Arc::ptr_eq(&actual,&path)),
                    address::RevisionAddressRetirement::Source(actual)=>assert!(Arc::ptr_eq(&actual,&source)),
                }
                returned+=1;
            }
        }
        assert_eq!(hash,saved);
        assert!(frames.is_retired());
        assert_eq!(allocated,released);
        assert_eq!(returned,2);
    }
}
}
'''.replace("CASES","\n".join(cases))
with tempfile.TemporaryDirectory(prefix="ra-",dir=ticket/"🗑️generated") as temporary:
    work=Path(temporary)
    source=work/"law.rs"
    source.write_text(header+actual+law)
    binary=work/("law.exe" if sys.platform=="win32" else "law")
    subprocess.run([shutil.which("rustc"),"--edition=2024","-A","private_interfaces","--test",str(source),"-o",str(binary)],check=True,timeout=60)
    subprocess.run([str(binary)],check=True,timeout=20)
print("Independent XML framing matched",len(cases),"address cases.")
