extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro_derive(ToValue)]
pub fn to_value(_: TokenStream) -> TokenStream { TokenStream::new() }

#[proc_macro_derive(FromValue)]
pub fn from_value(_: TokenStream) -> TokenStream { TokenStream::new() }
