extern crate proc_macro;
use proc_macro::TokenStream;
#[proc_macro_derive(RetireOwned)] pub fn retire(_:TokenStream)->TokenStream{TokenStream::new()}
