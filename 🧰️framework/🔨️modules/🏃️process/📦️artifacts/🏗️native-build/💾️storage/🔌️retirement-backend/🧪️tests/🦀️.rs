use super::*;

struct Named(&'static str);

impl Backend for Named {
    fn require_successful_child_retirement(&self, _: &dyn Any, _: &dyn Any, _: &dyn Any, _: &dyn Any) -> Result<(), String> { Err(self.0.to_owned()) }
    fn require_failed_birth_retirement(&self, _: &dyn Any, _: &dyn Any, _: &dyn Any) -> Result<(), String> { Err(self.0.to_owned()) }
    fn require_recovered_claim(&self, _: &dyn Any, _: &dyn Any, _: &dyn Any, _: &dyn Any, _: Option<&dyn Any>, _: bool) -> Result<(), String> { Err(self.0.to_owned()) }
    fn require_removed_birth_claim(&self, _: &dyn Any, _: &dyn Any, _: &dyn Any, _: &dyn Any) -> Result<(), String> { Err(self.0.to_owned()) }
}

fn name(bindings: &Bindings, mounted: bool) -> String {
    bindings.current(mounted).unwrap().require_failed_birth_retirement(&(), &(), &()).unwrap_err()
}

#[test]
fn a_mounted_volume_selects_the_persistent_backend_and_anything_else_the_fixed_one() {
    let mut bindings = Bindings::default();
    assert_eq!(bindings.current(true).err().as_deref(), Some("Native storage retirement backend is unbound: persistent"));
    assert_eq!(bindings.current(false).err().as_deref(), Some("Native storage retirement backend is unbound: fixed"));
    bindings.bind(Kind::Persistent, Arc::new(Named("persistent")));
    assert!(bindings.current(false).is_err());
    bindings.bind(Kind::Fixed, Arc::new(Named("fixed")));
    assert_eq!((name(&bindings, true), name(&bindings, false)), ("persistent".to_owned(), "fixed".to_owned()));
    bindings.bind(Kind::Fixed, Arc::new(Named("rebound")));
    assert_eq!(name(&bindings, false), "rebound");
}
