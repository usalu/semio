extern crate proc_macro;use proc_macro::*;
#[proc_macro_attribute] pub fn async_test(_:TokenStream,i:TokenStream)->TokenStream{let mut o:TokenStream="#[test]".parse().unwrap();let mut seen=false;for t in i{if !seen&&t.to_string()=="async"{seen=true;continue}o.extend([t])}o}
