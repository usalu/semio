//! 📉️ Counts what a conversion edge could not carry and reports one typed warning per kind, shared by every drawing edge.
use semio_framework_diagnostic::{Diagnostic,FaultCode,FaultScope,Severity,TextSpan};
use std::collections::BTreeMap;

/// 🧾️ Loss tally of one conversion, keyed by a language-neutral kind that becomes the diagnostic code `<prefix>.<kind>`.
pub struct Losses{prefix:&'static str,counts:BTreeMap<&'static str,usize>}
impl Losses{
 /// 🆕️ An empty tally whose codes start with `prefix`.
 pub fn new(prefix:&'static str)->Self{Self{prefix,counts:BTreeMap::new()}}
 /// ➕️ Records one dropped or approximated piece of information.
 pub fn add(&mut self,kind:&'static str){self.add_many(kind,1);}
 /// 🔢️ Records `count` occurrences of one kind.
 pub fn add_many(&mut self,kind:&'static str,count:usize){if count>0{*self.counts.entry(kind).or_insert(0)+=count;}}
 /// 📣️ One warning per kind, in kind order.
 pub fn diagnostics(self)->Vec<Diagnostic>{
  let prefix=self.prefix;
  self.counts.into_iter().map(|(kind,count)|Diagnostic{code:FaultCode::new(format!("{prefix}.{kind}")),severity:Severity::Warning,span:TextSpan::at(1,1),message:format!("{count} × {} not carried over",kind.replace('-'," ")),expected:None,scope:FaultScope::default()}).collect()
 }
}
