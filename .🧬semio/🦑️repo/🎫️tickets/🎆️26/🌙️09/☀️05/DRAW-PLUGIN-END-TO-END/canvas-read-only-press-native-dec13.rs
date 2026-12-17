use std::{cell::{Cell, RefCell}, marker::PhantomData};
#[derive(Clone, Copy, PartialEq, Debug)] struct Rect;
type NodeId = u32;
#[derive(Clone, Copy, Debug, Default)] struct ActionDescriptor;
mod semio_ui_action {
    #[derive(Debug, PartialEq)] pub enum BoundedActionFault { Structure, ItemCredits }
}
mod ui_render { #[derive(Clone, Copy, PartialEq, Debug)] pub struct PointerId(pub u64); }
mod semio_ui_wgpu_events {
    use super::*;
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum PointerButton { Primary, Middle, Secondary }
    #[derive(Clone, Copy, Debug, Default)]
    pub struct EventModifiers;
    #[derive(Clone, Copy, Debug)]
    pub enum UiEvent {
        PointerDown { x: f32, y: f32, button: PointerButton, modifiers: EventModifiers },
        PointerUp { x: f32, y: f32, button: PointerButton, modifiers: EventModifiers },
        PointerMove { x: f32, y: f32, modifiers: EventModifiers },
        Scroll { x: f32, y: f32, delta_y: f32, modifiers: EventModifiers },
        PointerLeave,
    }
    #[derive(Clone, Copy, Debug)]
    pub enum UiCommand {
        Scene { window_id: &'static str, node: NodeId, kind: SurfaceKind, event: UiEvent },
        App(&'static str),
    }
}
mod semio_ui_wgpu_input {
    use super::*;
    pub struct InputState<T> { pub errors: Vec<semio_ui_action::BoundedActionFault>, marker: PhantomData<T> }
    impl<T> InputState<T> {
        pub fn new() -> Self { Self { errors: vec![], marker: PhantomData } }
        pub fn record_action_fault(&mut self, e: semio_ui_action::BoundedActionFault) { self.errors.push(e); }
    }
}
mod semio_ui_declaration { pub mod ui {
    #[derive(Clone, Copy, Debug, PartialEq)] pub enum SurfaceKind { Canvas2d, InkCanvas }
} }
use semio_ui_declaration::ui::SurfaceKind;
use semio_ui_wgpu_events::{UiCommand, UiEvent, PointerButton, EventModifiers};
type Input = semio_ui_wgpu_input::InputState<ActionDescriptor>;
type Fault = semio_ui_action::BoundedActionFault;
#[derive(Clone)] struct Component { component_kind: SurfaceKind, host_id: String, tool: &'static str }
enum UiNode { ComponentScene(Component), Other }
struct SceneNode { spec: (UiNode,) }
struct Tree { node: SceneNode }
impl Tree { fn node(&self, n: NodeId) -> Option<&SceneNode> { (n == 1 || n == 2).then_some(&self.node) } }
#[derive(Clone, Copy)] struct Hit { node: NodeId }
struct Engine { tree: Tree, revision: u64, generation: u64, next_commands: Vec<UiCommand>, pending_commands: Vec<UiCommand>, reflected_hit: Option<Hit>, dispatches: u32 }
impl Engine {
    fn new() -> Self { Self {
        tree: Tree { node: SceneNode { spec: (UiNode::ComponentScene(Component { component_kind:SurfaceKind::Canvas2d, host_id:"host".into(), tool:"transformMove" }),) } },
        revision: 3, generation: 4, next_commands: vec![], pending_commands: vec![], reflected_hit: Some(Hit {node:1}), dispatches: 0,
    } }
    fn primary_press_scene_at(&self, _: &str, _:u64, _:f32, _:f32) -> Option<NodeId> { self.reflected_hit.map(|hit|hit.node) }
    fn tree(&self, _: &str) -> Option<&Tree> { Some(&self.tree) }
    fn tree_revision(&self, _: &str) -> Option<u64> { Some(self.revision) }
    fn surface_generation(&self, _: &str) -> Option<u64> { Some(self.generation) }
    fn driver_drag(&self) {}
    fn drain_commands(&mut self) -> Vec<UiCommand> { std::mem::take(&mut self.pending_commands) }
    fn dispatch_pointer_event_to_scene(&mut self, window_id: &str, pointer: u64, event: UiEvent, expected: NodeId) -> Vec<UiCommand> {
        assert_eq!(self.reflected_hit.map(|hit|hit.node),Some(expected));
        CHECKED.set(CHECKED.get()+1);
        self.dispatch_pointer_event(window_id,pointer,event)
    }
    fn dispatch_pointer_event(&mut self, _: &str, _:u64, _:UiEvent) -> Vec<UiCommand> {
        self.dispatches += 1;
        std::mem::take(&mut self.next_commands)
    }
}
fn stamp_window_clock(_: &mut Engine, _: &str) -> Option<()> { Some(()) }
fn apply_window_clock_caret(_: &str, _: Option<&()>) {}
fn ui_document_close_pending_for(_: &str) -> bool { CLOSING.get() }
fn retained_scene_target(_: &str, node: NodeId) -> Option<NodeId> { Some(node) }
fn claim_scene_pointer_owner(target: NodeId, _: ui_render::PointerId) -> bool { CLAIMED.set(Some(target)); true }
fn release_scene_pointer(_: ui_render::PointerId) { CLAIMED.set(None); }
const SCENE_INTENT_ID_BYTES: usize = 256;
#[derive(Default)] struct IntentSink { entries: Vec<(NodeId, SceneIntentEvent)> }
impl IntentSink {
    fn push(&mut self, _:u64, _:u64, _:Option<ui_render::PointerId>, _: &str, _: &str, node:NodeId, _:SurfaceKind, _: Rect, event:SceneIntentEvent, _:()) -> Result<(),Fault> {
        self.entries.push((node,event)); Ok(())
    }
}
thread_local! {
    static UI_ENGINE: RefCell<Engine> = RefCell::new(Engine::new());
    static FOCUSED_TABLE_STEPPER: RefCell<Option<()>> = const { RefCell::new(Some(())) };
    static FOCUSED_VFS_CONTROL: RefCell<Option<()>> = const { RefCell::new(Some(())) };
    static CLOSING: Cell<bool> = const { Cell::new(false) };
    static READS: Cell<u32> = const { Cell::new(0) };
    static CHECKED: Cell<u32> = const { Cell::new(0) };
    static CLAIMED: Cell<Option<NodeId>> = const { Cell::new(None) };
    static CHANGE: Cell<&'static str> = const { Cell::new("none") };
    static APPS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static SCENE_INTENTS: RefCell<IntentSink> = RefCell::new(IntentSink::default());
}
mod semio_renderer_wgpu_scene_state {
    use super::*;
    pub fn canvas_active_utility(scene: &Component) -> Option<String> { READS.set(READS.get()+1); Some(scene.tool.to_owned()) }
}
INTENT

mod receipts_drop_and_clipboard {
    use super::*;
    WITNESS
    pub(super) fn apply_ui_commands_with_canvas_pan(commands: &mut Vec<UiCommand>, pointer_id:Option<ui_render::PointerId>, pan: Option<(usize, ReadOnlyCanvasPanPress<'_>)>, input: &mut Input) {
        UI_ENGINE.with_borrow_mut(|engine| match CHANGE.get() {
            "tree" => engine.revision += 1,
            "surface" => engine.generation += 1,
            _ => {}
        });
        for (index, command) in commands.iter().enumerate() {
            match command {
                UiCommand::Scene { window_id, node, kind, event } => {
                    let pan = pan.filter(|(first, _)| index >= *first).map(|(_, pan)|pan);
                    apply_scene_ui_command_with_canvas_pan(window_id, *node, *kind, Rect, event, 1, pointer_id, pan, input);
                }
                UiCommand::App(action) => APPS.with_borrow_mut(|actions| actions.push(action)),
            }
        }
    }
    SCENE_COMMAND
}
mod pointer_dispatch { use super::*; DISPATCH }

fn prepare(kind: SurfaceKind, tool: &'static str, node: NodeId, window: &'static str, button: PointerButton, x: f32) -> UiEvent {
    let press = UiEvent::PointerDown {x: 2., y: 3., button, modifiers:EventModifiers};
    let returned = UiEvent::PointerDown {x, y: 3., button, modifiers:EventModifiers};
    UI_ENGINE.with_borrow_mut(|engine| {
        *engine=Engine::new();
        engine.tree.node.spec.0=UiNode::ComponentScene(Component { component_kind:kind, host_id:"host".into(), tool });
        engine.next_commands=vec![UiCommand::Scene {window_id:window,node,kind,event:returned}];
    });
    APPS.with_borrow_mut(Vec::clear); CHECKED.set(0); READS.set(0); CLAIMED.set(None); CLOSING.set(false); CHANGE.set("none");
    SCENE_INTENTS.with_borrow_mut(|q| q.entries.clear());
    FOCUSED_TABLE_STEPPER.with_borrow_mut(|value| *value=Some(()));
    press
}
#[test]
fn guarded_press_matches_only_the_original_target_and_generations() {
    for case in CASES {
        let (tool, kind, button, node, window, change, offset, hit, closing, expected, reads, dispatches) = case;
        let kind=if kind=="canvas" { SurfaceKind::Canvas2d } else { SurfaceKind::InkCanvas };
        let button=if button=="primary" { PointerButton::Primary } else { PointerButton::Secondary };
        let event=prepare(kind, tool, node, window, button, if offset {4.} else {2.});
        CHANGE.set(change);
        CLOSING.set(closing);
        if !hit { UI_ENGINE.with_borrow_mut(|engine|engine.reflected_hit=None) }
        let mut input=Input::new();
        pointer_dispatch::dispatch_presented_read_only_canvas_press("owned", ui_render::PointerId(5), event, &mut input);
        assert!(input.errors.is_empty());
        assert_eq!(READS.get(),reads,"{case:?}");
        assert_eq!(CHECKED.get(),dispatches,"{case:?}");
        assert_eq!(UI_ENGINE.with_borrow(|engine|engine.dispatches),dispatches,"{case:?}");
        SCENE_INTENTS.with_borrow(|intents| {
            assert_eq!(intents.entries.len(),usize::from(expected),"{case:?}");
            if let Some((node, SceneIntentEvent::PointerDown {button,read_only_canvas_pan,..}))=intents.entries.first() {
                assert_eq!((*node,*button,*read_only_canvas_pan),(1,0,true));
            }
        });
        assert_eq!(CLAIMED.get(),expected.then_some(1));
        assert!(FOCUSED_TABLE_STEPPER.with_borrow(|slot|slot.is_some()));
    }
}
#[test]
fn ordinary_primary_preserves_edit_route_without_preflight() {
    let event=prepare(SurfaceKind::Canvas2d,"select",1,"owned",PointerButton::Primary,2.);
    pointer_dispatch::dispatch_presented_ui_pointer_event("owned",ui_render::PointerId(5),event,&mut Input::new());
    assert_eq!(READS.get(),0);
    assert_eq!(CHECKED.get(),0);
    assert!(FOCUSED_TABLE_STEPPER.with_borrow(|slot|slot.is_none()));
    SCENE_INTENTS.with_borrow(|q| assert!(matches!(q.entries.as_slice(),[(1,SceneIntentEvent::PointerDown{button:0,read_only_canvas_pan:false,..})])));
}

#[test]
fn suppresses_app_retarget_and_keeps_previously_queued_work() {
    let event=prepare(SurfaceKind::Canvas2d,"transformMove",1,"owned",PointerButton::Primary,2.);
    UI_ENGINE.with_borrow_mut(|engine| {
        engine.pending_commands=vec![UiCommand::App("prior")];
        engine.next_commands=vec![UiCommand::App("retarget")];
    });
    let output=pointer_dispatch::dispatch_presented_read_only_canvas_press("owned",ui_render::PointerId(5),event,&mut Input::new());
    assert!(matches!(output.as_slice(), [UiCommand::App("prior")]));
    APPS.with_borrow(|apps| assert_eq!(apps, &["prior"]));
    assert!(CLAIMED.get().is_none());
}

#[test]
fn enqueues_only_one_matching_pan() {
    let event=prepare(SurfaceKind::Canvas2d,"transformMove",1,"owned",PointerButton::Primary,2.);
    UI_ENGINE.with_borrow_mut(|engine| engine.next_commands.push(engine.next_commands[0]));
    pointer_dispatch::dispatch_presented_read_only_canvas_press("owned",ui_render::PointerId(5),event,&mut Input::new());
    SCENE_INTENTS.with_borrow(|q| assert_eq!(q.entries.len(),1));
    assert_eq!(READS.get(),1);
}
