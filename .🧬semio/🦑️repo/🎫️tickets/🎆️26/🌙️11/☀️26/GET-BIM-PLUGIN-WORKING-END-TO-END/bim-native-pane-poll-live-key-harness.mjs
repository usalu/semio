(async function main() {
  const fs = require("fs"), dir = ".\uD83E\uDDECsemio/\uD83E\uDD91\uFE0Frepo/\uD83C\uDFAB\uFE0Ftickets/\uD83C\uDF86\uFE0F26/\uD83C\uDF19\uFE0F11/\u2600\uFE0F26/GET-BIM-PLUGIN-WORKING-END-TO-END/" + "\uD83D\uDDD1\uFE0Fgenerated/bim-pane-poll-live-key-probe/", row = JSON.parse(fs.readFileSync(dir + "review.json")).changes.find((x) => x.path.includes("\uD83E\uDEA2\uFE0Fbridge/\uD83E\uDD80\uFE0F.rs")), bytes = fs.readFileSync(dir + row.after);
  if (Bun.SHA256.hash(bytes, "hex") !== row.after)
    throw Error("source changed");
  const s = bytes.toString(), a = s.indexOf("fn pane_poll_matches_live<"), b = s.indexOf(`
pub async fn poll<`, a);
  if (a < 0 || b < 0)
    throw Error("function anchor");
  const func = s.slice(a, b), stub = `mod wit_pane_poll {
    pub struct Lifetime { pub instance_id:u32, pub activation_generation:u64, pub guest_lifetime:u64 }
    pub struct PanePollInput { pub lifetime:Lifetime, pub transition_sequence:u64, pub pane_epoch:u64, pub window_id:String, pub window_kind_id:String }
}
mod semio_plugin_reactor_app { pub trait PluginApp {} }
mod semio_plugin_reactor_lifecycle { pub mod life_instance_registry {
    use std::marker::PhantomData;
    use crate::semio_plugin_reactor_app::PluginApp;
    #[derive(Clone,Copy)] pub struct Lifetime { pub instance_id:u32, pub activation_generation:u64, pub guest_lifetime:u64 }
    pub struct Key(pub Lifetime); impl Key { pub fn lifetime(self)->Lifetime { self.0 } }
    pub struct PluginRuntime<P:PluginApp> { pub live:Option<Lifetime>, pub marker:PhantomData<P> }
    impl<P:PluginApp> PluginRuntime<P> { pub fn live_instance_key(&self,id:u32)->Result<Key,()> { self.live.filter(|v|v.instance_id==id).map(Key).ok_or(()) } }
} }
`, tests = `
#[cfg(test)] mod tests {
 use super::*; use std::marker::PhantomData;
 struct App; impl semio_plugin_reactor_app::PluginApp for App {}
 fn fact()->wit_pane_poll::PanePollInput { wit_pane_poll::PanePollInput { lifetime:wit_pane_poll::Lifetime { instance_id:3,activation_generation:7,guest_lifetime:9 },transition_sequence:1,pane_epoch:1,window_id:"p".into(),window_kind_id:"plan".into() } }
 fn runtime()->semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<App> { semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime { live:Some(semio_plugin_reactor_lifecycle::life_instance_registry::Lifetime {instance_id:3,activation_generation:7,guest_lifetime:9}),marker:PhantomData } }
 #[test] fn exact_and_replacement() { let mut r=runtime(); let mut x=fact(); assert!(pane_poll_matches_live(&r,&x)); x.lifetime.guest_lifetime=10; assert!(!pane_poll_matches_live(&r,&x)); x=fact(); x.lifetime.activation_generation=8; assert!(!pane_poll_matches_live(&r,&x)); x=fact(); r.live=None; assert!(!pane_poll_matches_live(&r,&x)); }
 #[test] fn bounds() { let r=runtime(); let mut x=fact(); x.transition_sequence=0; assert!(!pane_poll_matches_live(&r,&x)); x=fact();x.pane_epoch=0;assert!(!pane_poll_matches_live(&r,&x));x=fact();x.window_id="x".repeat(257);assert!(!pane_poll_matches_live(&r,&x));x=fact();x.window_kind_id.clear();assert!(!pane_poll_matches_live(&r,&x)); }
}
`, output = stub + `
` + func + tests;
  fs.writeFileSync(dir + "native-live-key-harness.rs", output);
  console.log(JSON.stringify({ bridge: row.after, harnessSha256: Bun.SHA256.hash(output, "hex") }));
})();
