import {readFileSync} from "node:fs";import {createHash} from "node:crypto";
const pin=JSON.parse(readFileSync(new URL("./timer-owner-pin.json",import.meta.url),"utf8")) as Record<string,string>;
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("anchor drift");return s.replace(a,b)}
export function build(){
 const m=new Map<string,{before:string,after:string}>();for(const [p,h] of Object.entries(pin)){const before=readFileSync(p,"utf8");if(createHash("sha256").update(before).digest("hex")!==h)throw Error("preimage drift "+p);m.set(p,{before,after:before})}
 const r=[...m].find(([p])=>p.endsWith("📮️requests/🦀️.rs"))![1];
 r.after=one(r.after,"    /// 📤️ Drains and returns every effect queued since the last drain, in request order —",`    /// 🎟️ Queues one effect only when its preallocated outbound slot is available.
    pub fn try_emit(&self, effect: Effect) -> Result<(), Effect> {
        let mut inner = self.inner.borrow_mut();
        if !inner.allocation_admitted || inner.outbound.len() >= REQUEST_OUTBOUND_SLOTS {
            return Err(effect);
        }
        inner.enqueue(self.instance, effect);
        Ok(())
    }

    /// 📤️ Drains and returns every effect queued since the last drain, in request order —`);
 const h=[...m].find(([p])=>p.endsWith("🌐host/🦀️.rs"))![1];
 h.after=one(h.after,"    pub async fn set_timer(&self, id: u64, after_ms: u64, repeat: bool) {",`    /// 🎟️ Attempts the outbound timer handoff and returns its unchanged owner on refusal.
    pub fn try_queue_timer(&self, id: u64, after_ms: u64) -> Result<(), Effect> {
        match &self.backend {
            HostBackend::Poll(registry) => registry.try_emit(Effect::SetTimer { id, after_ms, repeat: false }),
        }
    }

    pub async fn set_timer(&self, id: u64, after_ms: u64, repeat: bool) {`);
 const t=[...m].find(([p])=>p.endsWith("📮️requests/🧪️tests/🔬️request-registry/🦀️.rs"))![1];
 t.after+=`
#[test]
fn timer_outbound_capacity_refuses_without_consuming_the_effect() {
    let registry = RequestRegistry::new();
    let mut accepted = 0u64;
    let returned = loop {
        let effect = Effect::SetTimer { id: accepted, after_ms: 31, repeat: false };
        match registry.try_emit(effect) {
            Ok(()) => { accepted += 1; assert!(accepted < 100_000, "fixed outbound queue must saturate"); },
            Err(effect) => break effect,
        }
    };
    assert!(accepted > 0);
    assert!(matches!(returned, Effect::SetTimer { id, after_ms: 31, repeat: false } if id == accepted));
    assert_eq!(registry.drain().len(), accepted as usize);
    assert!(registry.try_emit(returned).is_ok());
    assert!(matches!(registry.drain().as_slice(), [Effect::SetTimer { id, after_ms: 31, repeat: false }] if *id == accepted));
}
`;
 return m
}
if(import.meta.main)console.log(JSON.stringify({files:build().size}));
