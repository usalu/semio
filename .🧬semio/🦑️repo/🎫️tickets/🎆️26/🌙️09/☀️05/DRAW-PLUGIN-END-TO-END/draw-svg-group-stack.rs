pub struct DrawGroupStack(Vec<DrawingGroupBody>);
impl std::ops::Deref for DrawGroupStack { type Target=Vec<DrawingGroupBody>; fn deref(&self)->&Self::Target { &self.0 } }
impl std::ops::DerefMut for DrawGroupStack { fn deref_mut(&mut self)->&mut Self::Target { &mut self.0 } }
impl semio_framework_value::retirement::RetireOwned for DrawGroupStack {
    type RetirementCursor = <Vec<DrawingGroupBody> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_ready(&self)->bool { true }
    fn retirement_cold_bytes(&self)->Option<usize> { None }
    fn retirement_seed(self)->Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn controlled_retirement_supported()->bool { <Vec<DrawingGroupBody> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
    fn controlled_retirement_supported_in(path:&semio_framework_value::retirement::RetirementSupport<'_>)->bool { path.supports::<DrawingGroupBody>() }
}
