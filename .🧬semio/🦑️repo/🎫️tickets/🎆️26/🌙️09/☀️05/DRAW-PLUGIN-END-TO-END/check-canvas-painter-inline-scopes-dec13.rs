
extern crate self as semio_renderer_wgpu_scene_state;
extern crate self as semio_ui_draw_contract;

use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GroupMark(u64);
#[derive(Debug, PartialEq, Eq)]
enum CanvasCandidatePaintError { InvalidPlan, Group(()), }
#[derive(Clone)]
pub enum CanvasScopeOp { Begin(Scope), End(u32) }
#[derive(Clone)]
pub struct Scope { identity: u32, opacity: f32, blend_mode: &'static str }
pub struct CanvasLayer(u8);
pub struct CanvasRasterRequests(Vec<u8>);
pub struct CanvasPaintOrder;
pub struct Viewport;
#[derive(Clone, Copy)]
pub struct Rect;

fn canvas_group_blend(name: &str) -> Option<()> { (name == "normal").then_some(()) }

#[derive(Default)]
struct DrawDouble { starts: usize, ends: usize, reject_end: bool, reject_begin: bool }
impl DrawDouble {
    fn begin_group(&mut self, _: Rect, _: f32, _: (), _: bool, serial: u64) -> Result<GroupMark, ()> {
        if self.reject_begin { return Err(()); }
        self.starts += 1;
        Ok(GroupMark(serial))
    }
    fn end_group(&mut self, _: GroupMark) -> Result<(), ()> {
        if self.reject_end { return Err(()); }
        self.ends += 1;
        Ok(())
    }
}
#[derive(Default)]
struct Context { draw: DrawDouble }

struct CountingAllocator;
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;
thread_local! {
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}
unsafe impl std::alloc::GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| {
            if let Some(counted) = count.get() { count.set(Some(counted + 1)); }
        });
        unsafe { std::alloc::System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }
}

fn make_painter(ops: Vec<CanvasScopeOp>) -> CanvasGroupPainter {
    let layers = vec![CanvasLayer(1)];
    let sources = vec![("image".to_owned(), "asset".to_owned())];
    let requests = CanvasRasterRequests(vec![4]);
    let pointers = (layers.as_ptr(), ops.as_ptr(), sources.as_ptr(), requests.0.as_ptr());
    ALLOCATIONS.with(|count| count.set(Some(0)));
    let painter = CanvasGroupPainter::new(layers, ops, sources, requests, Viewport, Rect, 99, 99, false, false, false);
    let allocations = ALLOCATIONS.with(|count| count.replace(None)).unwrap();
    assert_eq!(allocations, 0);
    assert_eq!((painter.layers.as_ptr(), painter.ops.as_ptr(), painter.sources.as_ptr(), painter.requests.as_ref().unwrap().0.as_ptr()), pointers);
    painter
}

fn start(identity: u32) -> CanvasScopeOp {
    CanvasScopeOp::Begin(Scope { identity, opacity: 0.9, blend_mode: "normal" })
}

#[test]
fn language_neutral_scope_cases() {
    for &(name, enters, mismatch, reject_gpu_end, successful_starts, successful_ends, depth) in CASES {
        let begins = (0..enters).map(|id| start(id as u32));
        let end = (enters > 0).then(|| CanvasScopeOp::End(if mismatch { 999 } else { (enters-1) as u32 }));
        let mut painter = make_painter(begins.chain(end).collect());
        let mut ctx = Context::default();
        for index in 0..enters {
            painter.index = index;
            let result = painter.execute_scope(&mut ctx);
            assert_eq!(result.is_ok(), index < GROUP_ALPHA_DEPTH, "{name}");
        }
        ctx.draw.reject_end = reject_gpu_end;
        if enters > 0 && enters <= GROUP_ALPHA_DEPTH {
            painter.index = enters;
            let result = painter.execute_scope(&mut ctx);
            assert_eq!(result.is_ok(), !mismatch && !reject_gpu_end, "{name}");
        }
        assert_eq!((ctx.draw.starts, ctx.draw.ends, painter.stack.iter().flatten().count()),
            (successful_starts, successful_ends, depth), "{name}");
    }
}

#[test]
fn a_failed_group_end_can_retry_the_exact_mark() {
    let mut painter = make_painter(vec![start(8),CanvasScopeOp::End(8)]);
    let mut ctx = Context::default();
    painter.execute_scope(&mut ctx).unwrap();
    painter.index=1;
    ctx.draw.reject_end=true;
    assert_eq!(painter.execute_scope(&mut ctx),Err(CanvasCandidatePaintError::Group(())));
    assert_eq!(painter.stack[0].unwrap().1,GroupMark(1));
    ctx.draw.reject_end=false;
    painter.execute_scope(&mut ctx).unwrap();
    assert!(painter.stack.iter().all(Option::is_none));
}

#[test]
fn refused_begin_does_not_consume_a_scope_generation() {
    let mut painter = make_painter(vec![start(8)]);
    let mut ctx = Context::default();
    ctx.draw.reject_begin = true;
    assert_eq!(painter.execute_scope(&mut ctx), Err(CanvasCandidatePaintError::Group(())));
    assert_eq!(painter.serial, 0);
    assert!(painter.stack.iter().all(Option::is_none));
    ctx.draw.reject_begin = false;
    painter.execute_scope(&mut ctx).unwrap();
    assert_eq!(painter.stack[0].unwrap().1, GroupMark(1));
}
