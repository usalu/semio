#[derive(Clone,Copy)]
enum FixtureOperatorFamily { Math, Merge, Extension }
struct FixtureOperator {kind:&'static str,family:FixtureOperatorFamily}
thread_local! {static FIXTURE_DISPATCH_OBSERVER:std::cell::RefCell<(Option<std::sync::Arc<std::sync::atomic::AtomicUsize>>,Option<std::sync::Arc<Mutex<Vec<String>>>>)>=const {std::cell::RefCell::new((None,None))};}
struct FixtureDispatchObservation;
impl FixtureDispatchObservation {
    fn counter(counter:std::sync::Arc<std::sync::atomic::AtomicUsize>)->Self {FIXTURE_DISPATCH_OBSERVER.with(|observer|observer.borrow_mut().0=Some(counter));Self}
    fn calls(calls:std::sync::Arc<Mutex<Vec<String>>>)->Self {FIXTURE_DISPATCH_OBSERVER.with(|observer|observer.borrow_mut().1=Some(calls));Self}
}
impl Drop for FixtureDispatchObservation {fn drop(&mut self){FIXTURE_DISPATCH_OBSERVER.with(|observer|*observer.borrow_mut()=(None,None));}}
impl neural::Operator for FixtureOperator {
    fn step_plan(&self,input:Dictionary,grant:semio_framework_value::RetainedCloneGrant)->Result<(neural::OperatorPlanAdmission,semio_framework_value::RetainedCloneProgress),(EvalError,Dictionary)>{neural::OperatorPlanAdmission::immediate(input,grant)}
    fn next_plan_copy_byte_demand(&self,_input:&Dictionary)->Result<usize,semio_framework_value::ValueError>{Ok(0)}
    fn next_plan_capacity_byte_demand(&self,_input:&Dictionary,_maximum_copy_bytes:usize)->Result<usize,semio_framework_value::ValueError>{Ok(0)}
    fn next_plan_release_byte_demand(&self,_input:&Dictionary)->Result<usize,semio_framework_value::ValueError>{Ok(0)}
    fn next_plan_depth_demand(&self,_input:&Dictionary)->Result<usize,semio_framework_value::ValueError>{Ok(1)}
    fn evaluate(&self,input:&Dictionary)->Result<Dictionary,EvalError> {
        FIXTURE_DISPATCH_OBSERVER.with(|observer|{let observer=observer.borrow();if let Some(counter)=&observer.0{counter.fetch_add(1,std::sync::atomic::Ordering::Relaxed);}if let Some(calls)=&observer.1{calls.lock().unwrap().push(self.kind.into());}});
        match self.family {FixtureOperatorFamily::Math=>test_math_bridge(self.kind,input),FixtureOperatorFamily::Merge=>test_dictionary_merge_bridge(self.kind,input),FixtureOperatorFamily::Extension=>test_extension_bridge(self.kind,input)}
    }
}
struct FixtureRegistryHost {host:Option<FlowHost>,retirement:neural::RegistryRetirement,observation:Option<FixtureDispatchObservation>}
impl FixtureRegistryHost {
    fn new(host:FlowHost,family:FixtureOperatorFamily)->Self {Self::new_at(host,family,semio_os_flow_operators::flow_extension_registry_generation())}
    fn new_at(host:FlowHost,family:FixtureOperatorFamily,generation:u64)->Self {
        let mut registry=neural::Registry::new();
        for kind in ["primitive.number","primitive.text","primitive.image","primitive.variable","math.add","math.passThrough","dictionary.merge","plugin.left","plugin.right"] {
            registry.register_operator(NeuronKindInfo{id:kind.into(),..Default::default()},vec![neural::OperatorImpl{schemas:vec![],operator:Box::new(FixtureOperator{kind,family})}],&[]);
        }
        let (registry,retirement)=neural::SharedRegistry::new(registry);
        let infos=host.kind_infos.clone();
        let mut host=host.with_operator_registry(registry,generation);host.set_neuron_kind_info_map(infos);
        Self{host:Some(host),retirement,observation:None}
    }
    fn retire_cold(mut self){self.close();}
    fn close(&mut self){
        if let Some(host)=self.host.take(){host.retire_cold();}
        for _ in 0..1_000_000 {
            if self.retirement.terminal_is_empty(){return;}
            let grant=self.retirement.exact_grant(64).unwrap();let copy=grant.maximum_copy_bytes;
            if let semio_framework_value::RetainedWorkPoll::Complete(turn)=funded(grant,|effect|self.retirement.close_step(copy,effect)){turn.result.unwrap();}
        }
        panic!("original fixture registry did not close");
    }
}
impl std::ops::Deref for FixtureRegistryHost {type Target=FlowHost;fn deref(&self)->&FlowHost{self.host.as_ref().unwrap()}}
impl std::ops::DerefMut for FixtureRegistryHost {fn deref_mut(&mut self)->&mut FlowHost{self.host.as_mut().unwrap()}}
impl Drop for FixtureRegistryHost {fn drop(&mut self){if std::thread::panicking(){std::mem::forget(self.host.take());std::mem::forget(std::mem::replace(&mut self.observation,None));return}self.close();}}

fn test_math_bridge(kind: &str, input: &Dictionary) -> Result<Dictionary, EvalError> {
    if kind == "primitive.number" {
        let value = input.get("value").and_then(|v| v.as_atom()).and_then(|a| a.as_f64()).unwrap_or(0.0);
        return Ok(channel_output("number", Dictionary::with_schema("number").insert("value", NeuralValue::Atom(Atom::Decimal(value)))));
    }
    if kind == "primitive.text" {
        let value = input.get("value").and_then(|v| v.as_atom()).and_then(|a| a.as_str()).unwrap_or_default();
        return Ok(channel_output("text", Dictionary::with_schema("text").insert("value", NeuralValue::Atom(Atom::String(value.into())))));
    }
    if kind == "primitive.image" {
        let value = input.get("dataUrl").and_then(|v| v.as_atom()).and_then(|a| a.as_str()).unwrap_or_default();
        return Ok(channel_output("image", Dictionary::with_schema("image").insert("dataUrl", NeuralValue::Atom(Atom::String(value.into())))));
    }
    if kind == "math.add" {
        let a = input.get("a").or_else(|| input.get("number")).and_then(|v| v.as_dictionary()).and_then(|d| d.get("value")).and_then(|v| v.as_atom()).and_then(|a| a.as_f64()).ok_or_else(|| EvalError::MissingInput("a".into()))?;
        let b = input.get("b").and_then(|v| v.as_dictionary()).and_then(|d| d.get("value")).and_then(|v| v.as_atom()).and_then(|a| a.as_f64()).unwrap_or(0.0);
        return Ok(channel_output("sum", Dictionary::with_schema("number").insert("value", NeuralValue::Atom(Atom::Decimal(a + b)))));
    }
    if kind == "math.passThrough" {
        let n = input.get("number").and_then(|v| v.as_dictionary()).and_then(|d| d.get("value")).and_then(|v| v.as_atom()).and_then(|a| a.as_f64()).ok_or_else(|| EvalError::MissingInput("number".into()))?;
        return Ok(channel_output("number", Dictionary::with_schema("number").insert("value", NeuralValue::Atom(Atom::Decimal(n)))));
    }
    if kind == "primitive.variable" {
        let name = input.get("name").and_then(|v| v.as_atom()).and_then(|a| a.as_str()).ok_or_else(|| EvalError::MissingInput("name".into()))?;
        let payload = input.get(name).and_then(|v| v.as_dictionary()).cloned().ok_or_else(|| EvalError::MissingInput(name.into()))?;
        return Ok(channel_output(name, payload));
    }
    Err(EvalError::UnknownKind(kind.into()))
}
