from pathlib import Path
import hashlib
import json

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"typed-native-receiving"
o.mkdir(exist_ok=True)
root=Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
relative=Path("🧰️framework/🔨️modules/🧵️job")
d=root/relative
entries=[]
def patch(s,a,z):
    assert s.count(a)==1,a
    return s.replace(a,z)
def write(name,s,base):
    f=o/name
    with f.open("x") as handle: handle.write(s)
    digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    entries.append({"candidate":name,"prior":digest(base),"destination":str(base.relative_to(root)),"sha256":digest(f)})
p=d/"🛬️receiving/🎟️work/🦀️.rs"
s=p.read_text()
a=s.index(" Receive(&'operation")
z=s.index("\n",a)
s=s[:z]+s[a:z].replace(" Receive(","\n ReceiveValue(",1)+s[z:]
s=patch(s,"matches!(self,Self::RecoverValue(_))", "matches!(self,Self::ReceiveValue(_)|Self::RecoverValue(_))")
write("operation.rs",s,p)

p=d/"🛬️receiving/🎟️state/🦀️.rs"
s=p.read_text()
s=patch(s,"crate::OriginalReceivingOperation::Receive(_)|crate::OriginalReceivingOperation::ReceiveWithWork(_)",
    "crate::OriginalReceivingOperation::Receive(_)|crate::OriginalReceivingOperation::ReceiveValue(_)|crate::OriginalReceivingOperation::ReceiveWithWork(_)")
s=patch(s,"crate::OriginalReceivingOperation::Receive(run)=>self.receive","crate::OriginalReceivingOperation::Receive(run)|crate::OriginalReceivingOperation::ReceiveValue(run)=>self.receive")
a="let retains_output=operation.is_typed();"
s=patch(s,a,a+"let active_typed=retains_output&&!operation.is_retirement();")
a="let(control,control_work)=if !plan.recovering_pending{(RetainedCloneProgress::default(),0)}"
s=patch(s,a,"let(control,control_work)=if active_typed{(crate::OriginalNativeReceivingOutcome::<T>::typed_placement()?,crate::OriginalNativeReceivingOutcome::<T>::typed_placement_work()?)}else if !plan.recovering_pending{(RetainedCloneProgress::default(),0)}")
write("receiver.rs",s,p)

p=d/"⏱️context/🛬️owned/🦀️.rs"
s=p.read_text()
a="if claiming{self.pay_original_scope_control(plan.control,plan.control_work)?}"
s=patch(s,a,"""if claiming{
   let (opening,work)=if typed&&!retirement{
    (semio_framework_job_receiving::retained_delta(plan.control,placement),
     plan.control_work.checked_sub(placement_work).ok_or_else(||ValueError::invariant("typed native receiving control work is below placement"))?)
   }else{(plan.control,plan.control_work)};
   self.pay_original_scope_control(opening,work)?;
  }""")
write("owned-context.rs",s,p)

p=d/"⏱️context/🦀️.rs"
s=p.read_text()
a=s.index("    /// ⏰️ Reports the actual deadline refusal")
api="""    /// 📦 Returns the actual typed outcome from the original active decoder and retains its separate Source refusal.
    pub fn with_native_receiving_exact_value<T: semio_framework_value_retained_clone::retirement::RetireOwned>(
        &mut self, out: &mut Option<OriginalNativeReceivingOutcome<T>>, quote: (RetainedCloneGrant, u64),
        operation: impl FnOnce(
            &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, RetainedCloneGrant,
        ) -> Result<T, ValueError>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.receiving.open(self.retained_grant()).map_err(OriginalTurnFailure::from)?;
        let mut operation = Some(operation);
        let floor = Self::quote_floor(quote.0);
        self.original_receiving_outcome_exact(
            out, Some(quote), floor,
            semio_framework_job_receiving::OriginalReceivingOperation::ReceiveValue(&mut |native, grant| {
                operation.take().expect("exact native typed callback ran once")(native, grant)
            }),
            true, None, None,
        )
    }

"""
s=s[:a]+api+s[a:]
write("step-context.rs",s,p)
with (o/"api.rs").open("x") as f:f.write(api)
with (o/"manifest.json").open("x") as f:json.dump(entries,f,ensure_ascii=False,indent=2)
print(o)
