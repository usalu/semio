import {readFileSync} from "node:fs";import {createHash} from "node:crypto";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/";
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("host timer anchor drift "+a);return s.replace(a,b)}
export function buildHostTimer(){
 const m=new Map<string,{before:string,after:string}>();for(const [suffix,sha]of [["⏲️timer-wheel/🦀️.rs","f7650fc90730305a47d3014365591cc357de62cc29519454ca97cd6a7037df1e"],["🧪️tests/🔬️component-unit/⏲️timers/🦀️.rs","6ea8edee679da7855c60528dc7432e74856247259ca672ef340ca463ac7b3154"]]){const path=base+suffix,before=readFileSync(path,"utf8");if(createHash("sha256").update(before).digest("hex")!==sha)throw Error("preimage drift "+path);m.set(path,{before,after:before})}
 const f=m.get(base+"⏲️timer-wheel/🦀️.rs")!;let s=f.before;
 s=one(s,"use std::cmp::Reverse;\nuse std::collections::{BinaryHeap, HashMap};","use std::collections::HashMap;");
 s=one(s,"    pub(super) cancelled: bool,","    heap_index: usize,");
 s=one(s,"    pub(super) order: BinaryHeap<Reverse<(u64, u64, TimerId)>>,","    pub(super) order: Vec<(u64, u64, TimerId)>,");
 s=one(s,"order: BinaryHeap::new()","order: Vec::new()");
 s=one(s,"TimerEntry { plugin: plugin.clone(), actor, generation, lane, expiry_ms: at_ms, repeat_ms, cancelled: false }","TimerEntry { plugin: plugin.clone(), actor, generation, lane, expiry_ms: at_ms, repeat_ms, heap_index: self.order.len() }");
 s=one(s,"        self.order.push(Reverse((at_ms, seq, id)));","        self.push_deadline((at_ms, seq, id));");
 const a=s.indexOf("    /// 🔕️ Disarms"),b=s.indexOf("    /// 🔔️ Pops every timer",a);if(a<0||b<0)throw Error("disarm anchors missing");
 const methods=`    fn swap_deadlines(&mut self, a: usize, b: usize) {
        self.order.swap(a, b);
        let first = self.order[a].2;
        let second = self.order[b].2;
        self.entries.get_mut(&first).expect("timer heap owner").heap_index = a;
        self.entries.get_mut(&second).expect("timer heap owner").heap_index = b;
    }

    fn sift_up(&mut self, mut at: usize) {
        while at > 0 {
            let parent = (at - 1) / 2;
            if self.order[parent] <= self.order[at] { break; }
            self.swap_deadlines(parent, at);
            at = parent;
        }
    }

    fn sift_down(&mut self, mut at: usize) {
        loop {
            let left = at * 2 + 1;
            if left >= self.order.len() { break; }
            let right = left + 1;
            let child = if right < self.order.len() && self.order[right] < self.order[left] { right } else { left };
            if self.order[at] <= self.order[child] { break; }
            self.swap_deadlines(at, child);
            at = child;
        }
    }

    fn push_deadline(&mut self, deadline: (u64, u64, TimerId)) {
        let at = self.order.len();
        self.order.push(deadline);
        self.entries.get_mut(&deadline.2).expect("timer heap owner").heap_index = at;
        self.sift_up(at);
    }

    fn remove_deadline(&mut self, at: usize) -> (u64, u64, TimerId) {
        let last = self.order.len() - 1;
        if at != last { self.swap_deadlines(at, last); }
        let removed = self.order.pop().expect("timer heap slot");
        if at < self.order.len() {
            if at > 0 && self.order[at] < self.order[(at - 1) / 2] { self.sift_up(at); }
            else { self.sift_down(at); }
        }
        removed
    }

    /// 🔕️ Removes one exact armed timer and its deadline, returning whether it was live.
    pub fn disarm(&mut self, id: TimerId) -> bool {
        let Some(at) = self.entries.get(&id).map(|entry| entry.heap_index) else { return false };
        self.remove_deadline(at);
        let entry = self.entries.remove(&id).expect("timer heap owner");
        if let Some(count) = self.per_plugin_counts.get_mut(&entry.plugin) { *count = count.saturating_sub(1); }
        true
    }

`;
 s=s.slice(0,a)+methods+s.slice(b);
 s=one(s,"    /// Cancelled entries are dropped here rather than rearmed — this is where lazy\n    /// [`WheelCore::disarm`] deletion actually reclaims heap/map space.\n","");
 s=one(s,"            let Some(&Reverse((expiry, _seq, id))) = self.order.peek() else { break };","            let Some(&(expiry, _seq, id)) = self.order.first() else { break };");
 s=one(s,"            self.order.pop();","            self.remove_deadline(0);");
 s=one(s,"            if entry.cancelled {\n                self.entries.remove(&id);\n                continue;\n            }\n","");
 s=one(s,"                    self.order.push(Reverse((next_expiry, seq, id)));","                    self.push_deadline((next_expiry, seq, id));");
 s=one(s,"    /// ⏰️ The earliest heaped expiry. A cancelled head may cause one harmless early driver turn;\n    /// bounded expiry processing discards it without an unbounded scan here.","    /// ⏰️ The earliest currently armed expiry.");
 s=one(s,"self.order.peek().map(|Reverse((expiry, _, _))| *expiry)","self.order.first().map(|(expiry, _, _)| *expiry)");
 f.after=s;
 const t=m.get(base+"🧪️tests/🔬️component-unit/⏲️timers/🦀️.rs")!;
 const native=`
#[semio_framework_async_macros::async_test]
async fn disarmed_far_future_deadlines_leave_no_retained_head_and_quota_reopens() {
    let mut wheel = WheelCore::new(1).await;
    let plugin = PackageId("cancel-proof".to_owned());
    for actor in 0..2048 {
        let id = wheel.arm(plugin.clone(), actor, 7, 0, 1_000_000, None).unwrap();
        assert_eq!(wheel.armed_count(&plugin), 1);
        assert!(wheel.disarm(id));
        assert!(!wheel.disarm(id));
        assert_eq!(wheel.armed_count(&plugin), 0);
        assert_eq!(wheel.next_expiry_ms(), None);
    }
    assert!(wheel.pop_expired(1_000_000).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn exact_cancel_preserves_equal_deadline_order_and_repeating_owner() {
    let mut wheel = WheelCore::new(4).await;
    let plugin = PackageId("cancel-order".to_owned());
    let first = wheel.arm(plugin.clone(), 1, 0, 0, 30, None).unwrap();
    let second = wheel.arm(plugin.clone(), 2, 0, 0, 30, Some(10)).unwrap();
    let cancelled = wheel.arm(plugin.clone(), 3, 0, 0, 10, None).unwrap();
    assert!(wheel.disarm(cancelled));
    assert_eq!(wheel.next_expiry_ms(), Some(30));
    let fired: Vec<_> = wheel.pop_expired_batch(30, 2).into_iter().map(|f| f.id).collect();
    assert_eq!(fired, vec![first, second]);
    assert_eq!(wheel.next_expiry_ms(), Some(40));
    assert!(wheel.disarm(second));
    assert_eq!(wheel.armed_count(&plugin), 0);
    assert_eq!(wheel.next_expiry_ms(), None);
}
`;
 t.after+=native;
 return m
}
if(import.meta.main)console.log(JSON.stringify({files:buildHostTimer().size}));
