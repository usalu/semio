pub struct DrawWorkStack(Vec<Work>);
impl std::ops::Deref for DrawWorkStack { type Target=Vec<Work>; fn deref(&self)->&Self::Target { &self.0 } }
impl std::ops::DerefMut for DrawWorkStack { fn deref_mut(&mut self)->&mut Self::Target { &mut self.0 } }
impl semio_framework_value::retirement::RetireOwned for DrawWorkStack {
    type RetirementCursor = <Vec<Work> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self)->bool { true }
    fn retirement_cold_bytes(&self)->Option<usize> { None }
    fn retirement_seed(self)->Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn controlled_retirement_supported()->bool { <Vec<Work> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path:&semio_framework_value::retirement::RetirementSupport<'_>)->bool { path.supports::<Work>() }
}
