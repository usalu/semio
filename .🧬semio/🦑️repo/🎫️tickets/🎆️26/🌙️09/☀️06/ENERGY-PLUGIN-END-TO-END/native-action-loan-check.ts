import {strict as assert} from "node:assert";
const energy="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const files={
 leaf:energy+"🧬️schema/🧬️mutations/🧳️native-singletons/🎯️action/🦀️.rs",
 editor:energy+"✏️editor/🎮️commands/🛬️action/🦀️.rs",
 value:"🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🦀️.rs",
 context:"🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs",
 invocation:"🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🏭️producer/🦀️.rs",
 authority:"🧰️framework/🔨️modules/🌱️value/🎟️control/📨️reply/🏭️producer-engine/🦀️.rs",
 retirement:"🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🦀️.rs",
};
const text:Record<string,string>={};
for(const [key,path] of Object.entries(files)){text[key]=await Bun.file(path).text();console.log(key+" "+new Bun.CryptoHasher("sha256").update(text[key]).digest("hex"));}
const has=(key:string,needle:string)=>assert.ok(text[key].includes(needle),key+" missing "+needle);
for(const n of ["fn requires_original_birth(","fn requires_original_control(","fn close_original_birth_step(","fn close_original_into","fn recover_close_original_into"])has("leaf",n);
for(const n of ["pub fn advance_pending(","pub fn recover_pending_own(","pub fn recover_pending_nested(","if self.action.pending(){return fail","if original.is_none()&&self.requires_original_control()","if recover&&selected==identity&&was_original==is_original"])has("value",n);
assert.ok(!text.leaf.includes("fn recover_pending_own("));assert.ok(!text.leaf.includes("fn recover_pending_nested("));
for(const n of ["receiver.begin_close_into(effect,reply)","receiver.close_into(body,effect,reply)","fn receiver_step<M>"])has("editor",n);
assert.ok(!text.editor.includes("receiver.close_original_into("));assert.ok(!text.editor.includes("receiver.recover_close_original_into("));
for(const n of ["pub fn with_native_retirement<T>","pub fn with_original_source_effect<R>"])has("context",n);
for(const n of ["OriginalEffectAuthority::new(InvocationProducer{source})","if !authority.drive(&mut context,effect,&mut action)?"])has("invocation",n);
for(const n of ["OriginalEffectCallbackMode::Recover","self.active==Some(action.invocation.action)","action.invocation.work==effect.work_identity().action_identity()"])has("authority",n);
for(const n of ["pub fn receive_original_effect<P>","frame:&mut decoding::NativeReceivingEffect<P::Failure>","authority:&mut decoding::OriginalEffectAuthority<P>"])has("retirement",n);
console.log("PASS exact source boundaries; no native execution or modified product owner");
