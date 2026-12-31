import { createTwoFilesPatch } from "diff";
import { createHash } from "node:crypto";
const path = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native-singletons/🎯️action/🦀️.rs";
const before = await Bun.file(path).text();
const expected = "dd46eb8961258c513402b47c0a40a58cf5557ee2ad7ded4cb8b07e0285c32a37";
const digest = (s: string) => createHash("sha256").update(s).digest("hex");
if (digest(before) !== expected) throw Error("live leaf preimage changed");
const declaration = " fn ready(&self)->bool;";
const implementation = " fn ready(&self)->bool{self.inner.as_ref().is_some_and(|inner|inner.output_ready())}";
const declarationAdd = ` fn advance_pending(&self)->bool;
 fn pending_own_request(&self)->Option<(usize,u64,RetainedCloneGrant)>;
 fn pending_own_action(&self)->bool;
 fn pending_nested_action(&self)->bool;
 fn recover_pending_own(&mut self,control:&mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<_,_>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>;
 fn recover_pending_nested(&mut self,control:&mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<_,_>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>;
`;
const implementationAdd = ` fn advance_pending(&self)->bool{self.inner.as_ref().is_some_and(|inner|inner.advance_pending())}
 fn pending_own_request(&self)->Option<(usize,u64,RetainedCloneGrant)>{self.inner.as_ref().and_then(|inner|inner.pending_own_request())}
 fn pending_own_action(&self)->bool{self.inner.as_ref().is_some_and(|inner|inner.pending_own_action())}
 fn pending_nested_action(&self)->bool{self.inner.as_ref().is_some_and(|inner|inner.pending_nested_action())}
 fn recover_pending_own(&mut self,control:&mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<_,_>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{match self.inner.as_mut(){Some(inner)=>inner.recover_pending_own(control),None=>RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(invalid().into()),work:0})}}
 fn recover_pending_nested(&mut self,control:&mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<_,_>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{match self.inner.as_mut(){Some(inner)=>inner.recover_pending_nested(control),None=>RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(invalid().into()),work:0})}}
`;
for (const anchor of [declaration,implementation]) if (before.split(anchor).length !== 2) throw Error("seam anchor changed");
const after=before.replace(declaration,declarationAdd+declaration).replace(implementation,implementationAdd+implementation);
await Bun.write(new URL("./native-action-pending-seam.patch",import.meta.url),createTwoFilesPatch("a/"+path,"b/"+path,before,after));
console.log(`pre=${digest(before)} post=${digest(after)}`);
