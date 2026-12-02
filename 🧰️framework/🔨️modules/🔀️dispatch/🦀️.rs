//! 🔀️ `semio_framework_dispatch_macros` — the O1 (drop-dyn-dispatch) replacement mechanism.
//!
//! Two macros that work together across crate boundaries:
//!
//! - `#[dyn_enum]` (attribute, on a trait declaration) re-emits the trait UNCHANGED and additionally
//!   emits a hidden, `#[macro_export]`ed `macro_rules! __semio_dispatch_<TraitName>` that has CAPTURED
//!   the trait's method signatures as literal tokens. This is the standard technique for cross-crate
//!   signature capture: a `macro_rules!` item, once `#[macro_export]`ed, is reachable from any other
//!   crate via `use that_crate::__semio_dispatch_<TraitName>;` (verified empirically — see
//!   `📓️terra-dyn-enum-macro-report.md` §"cross-crate probe" — `#[macro_export]` binds the macro at the
//!   CRATE ROOT, and even same-crate call sites in a different module need that same `use`).
//! - `dyn_enum_close!` (function-like, `dyn_enum_close! { enum E: Trait { V(Ty), .. } }`, at the site that
//!   closes the set) parses the small DSL, emits the real `enum`, one `impl From<VariantTy> for E` per
//!   variant (`From` is E1 — an externally-declared trait, its `fn from` stays sync), and an invocation
//!   of the captured `__semio_dispatch_<TraitName>!` macro that expands to `impl Trait for E`, `match`ing
//!   `self` and delegating every method (`.await` present exactly when the trait method hands back a
//!   future — written `async fn`, or written `fn .. -> impl Future<Output = T> + Send`, the shape a port
//!   MUST declare once its call site reaches it behind a generic parameter and needs a provably `Send`
//!   future; the delegate of such a method is emitted as `async fn .. -> T`, because two match arms
//!   cannot unify two distinct opaque future types in one return position).
//!
//! ## Why every fn in this crate is plain `fn`, never `async fn`
//!
//! O1 mandates the literal `async` keyword on every first-party fn, with exactly five exception classes
//! (E1–E5, `📌️important.md`). **This whole crate falls under E3** ("proc-macro entry points"), not just
//! its two `#[proc_macro]`/`#[proc_macro_attribute]` entries: `#[proc_macro_derive]`/`#[proc_macro]`/
//! `#[proc_macro_attribute]` functions MUST have the exact signature `fn(TokenStream) -> TokenStream`
//! (rustc calls them synchronously during macro expansion — there is no executor at that point in
//! compilation, so `async fn` there is not merely disallowed by convention, it is a hard compile error).
//! Every helper this crate calls is reached exclusively from that synchronous call graph, transitively,
//! so making a helper `async fn` would force an `.await` with nothing to drive it — there is no legal
//! place in a proc-macro crate for an E5 executor bridge (E5 is capped at one per crate and this crate
//! does zero I/O/waiting, so even that exception does not apply). **This is not a style choice**: I
//! verified it by compiling the sibling `semio-framework-schema-derive` crate, which the asyncify tooling
//! left with `pub async fn derive_artifact_schema(..)`, and it fails with rustc's own words: `error:
//! derive proc macro has incorrect signature … expected fn(TokenStream) -> TokenStream, found
//! fn(TokenStream) -> impl Future<..>` (pasted verbatim in the report). That sibling crate is
//! currently BROKEN by the same blind async-ification; flagged, not fixed here
//! (out of my packet's path scope).

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::{
    braced, parenthesized,
    parse::{Parse, ParseStream},
    Attribute, FnArg, Ident, ItemTrait, Pat, Path, Receiver, Signature, Token, TraitItem, TraitItemFn, Type, TypeParamBound, Visibility,
};

//#region 🔖️Receiver classification

/// 🖐️ The four receiver shapes `dyn_enum` can delegate through. Anything else (no receiver at all,
/// or an explicit self-type other than `Arc<Self>` — `Box<Self>`/`Rc<Self>`/`Pin<&mut Self>`/…) is a
/// hard rejection, reported at the method that has it.
enum ReceiverKind {
    ByValue,
    ByRef,
    ByMutRef,
    Arc,
}

/// 🔎 Reads a method's `self` receiver into a [`ReceiverKind`], or an error naming the method when
/// there is no receiver at all (an associated function — cannot be delegated through an enum VALUE)
/// or the receiver is an explicit self-type this macro does not understand.
fn classify_receiver(method_name: &Ident, sig: &Signature) -> syn::Result<ReceiverKind> {
    let Some(receiver) = sig.receiver() else {
        return Err(syn::Error::new_spanned(
            sig,
            format!(
                "dyn_enum: `{method_name}` has no `self` receiver (it is an associated function) and cannot be \
                 delegated through an enum VALUE — give it a `&self`/`&mut self`/`self`/`self: Arc<Self>` \
                 receiver, or move it out of this trait"
            ),
        ));
    };
    classify_receiver_ty(method_name, receiver)
}

fn classify_receiver_ty(method_name: &Ident, receiver: &Receiver) -> syn::Result<ReceiverKind> {
    if receiver.colon_token.is_none() {
        return Ok(match (&receiver.reference, &receiver.mutability) {
            (Some(_), Some(_)) => ReceiverKind::ByMutRef,
            (Some(_), None) => ReceiverKind::ByRef,
            (None, _) => ReceiverKind::ByValue,
        });
    }
    if is_arc_self_type(&receiver.ty) {
        return Ok(ReceiverKind::Arc);
    }
    Err(syn::Error::new_spanned(
        &receiver.ty,
        format!(
            "dyn_enum: `{method_name}` has an explicit `self: {}` receiver — only `&self`, `&mut self`, `self` \
             and `self: Arc<Self>` are supported for enum delegation",
            quote!(#receiver)
        ),
    ))
}

/// 🔗 Structural check for `Arc<Self>` (no type resolution available in a proc-macro — this matches the
/// LAST path segment being literally `Arc` with one generic type argument that is literally `Self`).
fn is_arc_self_type(ty: &Type) -> bool {
    let Type::Path(type_path) = ty else { return false };
    let Some(segment) = type_path.path.segments.last() else { return false };
    if segment.ident != "Arc" {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else { return false };
    matches!(
        args.args.first(),
        Some(syn::GenericArgument::Type(Type::Path(inner))) if inner.path.is_ident("Self")
    )
}

//#endregion 🔖️Receiver classification

//#region 🔖️Parameter analysis

/// 📛 Every non-`self` parameter must bind a plain identifier (`x: T`, optionally `mut x: T`) so the
/// generated delegate can forward it by name — a destructuring pattern (`(a, b): (T, U)`) has no single
/// expression that reproduces it as a call argument. Returns the forwarding identifiers AND a
/// `mut`-stripped clone of each `FnArg` (a `mut` pattern the delegate only READS, never mutates, would
/// otherwise warn `unused_mut` — this repo's gates treat warnings as errors in some lanes).
fn simple_ident_params(method_name: &Ident, sig: &Signature) -> syn::Result<(Vec<Ident>, Punctuated<FnArg, Token![,]>)> {
    let mut names = Vec::new();
    let mut inputs = Punctuated::new();
    for arg in &sig.inputs {
        match arg {
            FnArg::Receiver(receiver) => inputs.push(FnArg::Receiver(receiver.clone())),
            FnArg::Typed(pat_type) => {
                let Pat::Ident(pat_ident) = pat_type.pat.as_ref() else {
                    return Err(syn::Error::new_spanned(
                        &pat_type.pat,
                        format!(
                            "dyn_enum: `{method_name}` has a parameter pattern that is not a plain identifier — \
                             rename it (e.g. `(a, b): (T, U)` → `pair: (T, U)`) so the generated delegate can \
                             forward it by name"
                        ),
                    ));
                };
                names.push(pat_ident.ident.clone());
                let mut pat_type = pat_type.clone();
                if let Pat::Ident(pat_ident) = pat_type.pat.as_mut() {
                    pat_ident.mutability = None;
                }
                inputs.push(FnArg::Typed(pat_type));
            }
        }
    }
    Ok((names, inputs))
}

//#endregion 🔖️Parameter analysis

//#region 🔖️Return-position analysis

/// ⏳️ How a method hands its result back, which decides the SHAPE of its delegate.
enum ReturnShape {
    /// 🧾️ Anything an enum delegate can return verbatim — a concrete type, `()`, or the opaque type
    /// of an `async fn` (whose delegate is itself an `async fn`, so both sides are the SAME opaque
    /// type and the arms unify through the one `async` body).
    Plain,
    /// 🔮️ `-> impl Future<Output = T> + ..` on a NON-`async` method: the declared return is opaque,
    /// and N match arms would each produce a DIFFERENT opaque future type in one return position
    /// (`E0308`). The delegate is emitted as `async fn .. -> T` with `.await` in every arm instead —
    /// legal because Rust accepts an `async fn` implementation against an `impl Future` declaration,
    /// and the one `async` body is one type no matter how many arms it matches. `T` is the only
    /// thing that has to be nameable, and it always is: it is the tokens the trait already wrote.
    FutureOutput(Type),
}

/// 📖️ Reads a method's return position into a [`ReturnShape`]. Only a bound whose LAST path segment
/// is literally `Future` counts (`Future`, `core::future::Future`, `std::future::Future` — there is
/// no type resolution inside a proc-macro), and only on a method that is not already `async`. An
/// `impl Future` with no `Output = ..` binding is the one hard rejection: the delegate has no name
/// to give its own return type. Any other `impl Trait` return is left [`ReturnShape::Plain`] and
/// keeps the pre-existing behaviour, which is correct for a one-variant set and an honest `E0308`
/// for a larger one.
fn classify_return(method_name: &Ident, sig: &Signature) -> syn::Result<ReturnShape> {
    if sig.asyncness.is_some() {
        return Ok(ReturnShape::Plain);
    }
    let syn::ReturnType::Type(_, ty) = &sig.output else {
        return Ok(ReturnShape::Plain);
    };
    let Type::ImplTrait(impl_trait) = ty.as_ref() else {
        return Ok(ReturnShape::Plain);
    };
    let future_bound = impl_trait.bounds.iter().find_map(|bound| match bound {
        TypeParamBound::Trait(trait_bound) => trait_bound.path.segments.last().filter(|segment| segment.ident == "Future"),
        _ => None,
    });
    let Some(segment) = future_bound else {
        return Ok(ReturnShape::Plain);
    };
    let output = match &segment.arguments {
        syn::PathArguments::AngleBracketed(args) => args.args.iter().find_map(|arg| match arg {
            syn::GenericArgument::AssocType(assoc) if assoc.ident == "Output" => Some(assoc.ty.clone()),
            _ => None,
        }),
        _ => None,
    };
    output.map(ReturnShape::FutureOutput).ok_or_else(|| {
        syn::Error::new_spanned(
            ty,
            format!(
                "dyn_enum: `{method_name}` returns `impl Future` without a named `Output = ..` — the generated \
                 delegate is an `async fn` and has no way to name its own return type; write \
                 `impl Future<Output = T> + Send`"
            ),
        )
    })
}

//#endregion 🔖️Return-position analysis

//#region 🔖️`#[dyn_enum]` — trait capture

/// 🪄️ Re-emits `item` (a trait declaration) UNCHANGED, plus a hidden `__semio_dispatch_<Name>!`
/// `macro_rules!` capturing its method signatures for `dyn_enum_enum!` to close later. Never fails the
/// trait declaration itself — a structural blocker (no-receiver method, associated type/const, a
/// parameter that cannot be forwarded, or `self: Arc<Self>` mixed with `&mut self` on the same trait)
/// is instead baked into the captured macro as a `compile_error!`, so it surfaces exactly where someone
/// tries to CLOSE an enum over the trait, not merely because the trait was annotated.
pub fn expand_dyn_enum_attribute(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let delegation = !attr.is_empty();
    if delegation && !syn::parse2::<Ident>(attr.clone()).is_ok_and(|name| name == "delegate") {
        return Err(syn::Error::new_spanned(attr, "dyn_enum: the attribute takes no arguments or the explicit `delegate` capability"));
    }
    let item_trait: ItemTrait = syn::parse2(item)?;
    let dispatch_macro = build_dispatch_macro(&item_trait);
    let delegate = if delegation { build_typed_delegation(&item_trait)? } else { TokenStream::new() };
    let item_trait = without_async_fn(item_trait);
    Ok(quote! {
        #item_trait
        #dispatch_macro
        #delegate
    })
}

/// 🪄️ Declares every `async fn` of the re-emitted trait as `fn .. -> impl Future<Output = T>` (and wraps a default body in `async move`), so the trait never trips `async_fn_in_trait`; implementors may still write `async fn`, and `Send` stays structural (R3).
fn without_async_fn(mut item: ItemTrait) -> ItemTrait {
    for entry in &mut item.items {
        let TraitItem::Fn(method) = entry else { continue };
        if method.sig.asyncness.take().is_none() {
            continue;
        }
        let value: Type = match &method.sig.output {
            syn::ReturnType::Default => syn::parse_quote!(()),
            syn::ReturnType::Type(_, ty) => (**ty).clone(),
        };
        method.sig.output = syn::parse_quote!(-> impl ::core::future::Future<Output = #value>);
        if let Some(block) = method.default.take() {
            method.default = Some(syn::parse_quote!({ async move #block }));
        }
    }
    item
}

/// 🎟️ A typed owner can customize lifecycle methods while forwarding the original borrowed contract.
/// 📦️ Every forwarded future is boxed so the layout query of a delegating future stops at a pointer instead of recursing through the target's whole async chain (rustc "queries overflow the depth limit", depth 130 over `VcsArtifactApp`/`EditorApp` and the closed per-plugin enums).
fn build_typed_delegation(item: &ItemTrait) -> syn::Result<TokenStream> {
    if !item.generics.params.is_empty() || item.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(&item.generics, "dyn_enum delegate: place generic parameters on the concrete target; the delegated contract must be monomorphic"));
    }
    let name = &item.ident;
    let delegate = format_ident!("{}Delegate", name);
    let visibility = &item.vis;
    let supertraits = &item.supertraits;
    let bounds = if supertraits.is_empty() { quote!{Sized} } else { quote!{#supertraits + Sized} };
    let mut defaults = Vec::new();
    let mut forwarding = Vec::new();
    for entry in &item.items {
        let TraitItem::Fn(method) = entry else {
            return Err(syn::Error::new_spanned(entry, "dyn_enum delegate: only borrowed methods can delegate to one original target"));
        };
        let sig = &method.sig;
        let method_name = &sig.ident;
        let typed = sig.inputs.iter().filter_map(|input|match input{FnArg::Typed(input)=>Some(&input.ty),_=>None});
        let output = &sig.output;
        let generics = &sig.generics;
        if contains_self_type(quote!{#(#typed)* #output #generics}) || sig.unsafety.is_some() || sig.abi.is_some() || sig.variadic.is_some() {
            return Err(syn::Error::new_spanned(sig, "dyn_enum delegate: the target must expose safe borrowed Rust methods without Self-valued inputs or outputs"));
        }
        let receiver = match classify_receiver(method_name, sig)? {
            ReceiverKind::ByRef => quote!{#delegate::delegate_ref(self)},
            ReceiverKind::ByMutRef => quote!{#delegate::delegate_mut(self)},
            _ => return Err(syn::Error::new_spanned(sig, "dyn_enum delegate: ownership stays with the concrete delegate; only &self and &mut self receivers are supported")),
        };
        let (args, inputs) = simple_ident_params(method_name, sig)?;
        let generics = &sig.generics;
        let where_clause = &sig.generics.where_clause;
        let attributes = &method.attrs;
        let declared_output = &sig.output;
        let shape = classify_return(method_name, sig)?;
        let (asyncness, output) = match &shape {
            ReturnShape::Plain => (sig.asyncness.map(|token| quote!{#token}), quote!{#declared_output}),
            ReturnShape::FutureOutput(ty) => (Some(quote!{async}), quote!{-> #ty}),
        };
        let await_result = asyncness.as_ref().map(|_|quote!{.await});
        let value = match (&shape, &sig.output) {
            (ReturnShape::FutureOutput(ty), _) => Some(quote!{#ty}),
            (ReturnShape::Plain, _) if sig.asyncness.is_none() => None,
            (ReturnShape::Plain, syn::ReturnType::Default) => Some(quote!{()}),
            (ReturnShape::Plain, syn::ReturnType::Type(_, ty)) => Some(quote!{#ty}),
        };
        defaults.push(match value {
            Some(value) => quote!{
                #(#attributes)*
                fn #method_name #generics (#inputs) -> impl ::core::future::Future<Output = #value> #where_clause {
                    async move { ::std::boxed::Box::pin(#name::#method_name(#receiver #(, #args)*)).await }
                }
            },
            None => quote!{
                #(#attributes)*
                #asyncness fn #method_name #generics (#inputs) #output #where_clause {
                    #name::#method_name(#receiver #(, #args)*) #await_result
                }
            },
        });
        forwarding.push(quote!{
            #(#attributes)*
            #asyncness fn #method_name #generics (#inputs) #output #where_clause {
                #delegate::#method_name(self #(, #args)*) #await_result
            }
        });
    }
    Ok(quote!{
        #[doc = "🎟️ Explicit typed delegation retains the actual target and permits authored lifecycle overrides."]
        #visibility trait #delegate: #bounds {
            type Target: #name;
            fn delegate_ref(&self) -> &Self::Target;
            fn delegate_mut(&mut self) -> &mut Self::Target;
            #(#defaults)*
        }
        impl<__SemioDelegate: #delegate> #name for __SemioDelegate {
            #(#forwarding)*
        }
    })
}

/// 🔎️ Target identity cannot silently become the distinct owner's Self type.
fn contains_self_type(tokens:TokenStream)->bool{tokens.into_iter().any(|token|match token{proc_macro2::TokenTree::Ident(name)=>name=="Self",proc_macro2::TokenTree::Group(group)=>contains_self_type(group.stream()),_=>false})}

/// 🧼️ Rewrites every path that starts with the `crate` keyword into `$crate`, so a signature captured from the trait's own crate names the same item wherever the closing enum is declared.
fn hygienic_crate_paths(tokens: TokenStream) -> TokenStream {
    use proc_macro2::{Group, Punct, Spacing, TokenTree};
    let mut output = Vec::new();
    let mut iterator = tokens.into_iter().peekable();
    while let Some(token) = iterator.next() {
        match token {
            TokenTree::Ident(name) if name == "crate" && matches!(iterator.peek(), Some(TokenTree::Punct(next)) if next.as_char() == ':') => {
                output.push(TokenTree::Punct(Punct::new('$', Spacing::Alone)));
                output.push(TokenTree::Ident(name));
            }
            TokenTree::Group(group) => {
                let mut rewritten = Group::new(group.delimiter(), hygienic_crate_paths(group.stream()));
                rewritten.set_span(group.span());
                output.push(TokenTree::Group(rewritten));
            }
            other => output.push(other),
        }
    }
    output.into_iter().collect()
}

/// 🏗️ Builds the whole `#[macro_export] macro_rules! __semio_dispatch_<Name> { .. }` item.
fn build_dispatch_macro(item_trait: &ItemTrait) -> TokenStream {
    let macro_name = dispatch_macro_ident(&item_trait.ident);
    let body = hygienic_crate_paths(analyze_and_build_body(item_trait));
    quote! {
        #[doc(hidden)]
        #[macro_export]
        macro_rules! #macro_name {
            ($enum_name:ident { $($variant:ident($ty:ty)),* $(,)? }) => {
                #body
            };
        }
    }
}

fn dispatch_macro_ident(trait_name: &Ident) -> Ident {
    format_ident!("__semio_dispatch_{}", trait_name)
}

/// 🧮 Either the real `impl Trait for $enum_name { .. }` (plus supertrait assertions), or a
/// `compile_error!` standing in for it — chosen ONCE here, since the trait's own shape (not the
/// variant list, which is not known until `dyn_enum_enum!` runs) is what determines whether it can be
/// delegated at all.
fn analyze_and_build_body(item_trait: &ItemTrait) -> TokenStream {
    let mut errors: Vec<syn::Error> = Vec::new();
    let mut methods: Vec<&TraitItemFn> = Vec::new();

    for trait_item in &item_trait.items {
        match trait_item {
            TraitItem::Fn(method) => methods.push(method),
            TraitItem::Type(assoc_type) => errors.push(syn::Error::new_spanned(
                assoc_type,
                format!(
                    "dyn_enum: associated type `{}` cannot be enum-delegated (an enum has no single type to give \
                     it) — remove it from this trait, or hand-write `impl {} for <YourEnum>` instead of closing \
                     it with dyn_enum!",
                    assoc_type.ident, item_trait.ident
                ),
            )),
            TraitItem::Const(assoc_const) => errors.push(syn::Error::new_spanned(
                assoc_const,
                format!(
                    "dyn_enum: associated const `{}` cannot be enum-delegated (an enum has no single value to \
                     give it) — remove it from this trait, or hand-write `impl {} for <YourEnum>` instead of \
                     closing it with dyn_enum!",
                    assoc_const.ident, item_trait.ident
                ),
            )),
            other => errors.push(syn::Error::new_spanned(other, "dyn_enum: unrecognized trait item — only methods are supported for enum delegation")),
        }
    }

    let mut receiver_kinds: Vec<ReceiverKind> = Vec::new();
    for method in &methods {
        match classify_receiver(&method.sig.ident, &method.sig) {
            Ok(kind) => receiver_kinds.push(kind),
            Err(error) => errors.push(error),
        }
    }
    let has_arc_receiver = receiver_kinds.iter().any(|kind| matches!(kind, ReceiverKind::Arc));
    let has_mut_ref_receiver = receiver_kinds.iter().any(|kind| matches!(kind, ReceiverKind::ByMutRef));
    if has_arc_receiver && has_mut_ref_receiver {
        errors.push(syn::Error::new_spanned(
            &item_trait.ident,
            format!(
                "dyn_enum: `{}` mixes a `self: Arc<Self>` method with a `&mut self` method — this cannot be \
                 auto-delegated (an `Arc<Self>` method requires every variant to store `Arc<Concrete>`, and \
                 `&mut self` cannot safely reach through a shared `Arc`); split the trait, or hand-write the \
                 `&mut self` method's delegation yourself",
                item_trait.ident
            ),
        ));
    }

    let mut delegate_methods = Vec::new();
    if errors.is_empty() {
        for method in &methods {
            match build_delegate_method(&item_trait.ident, method) {
                Ok(tokens) => delegate_methods.push(tokens),
                Err(error) => errors.push(error),
            }
        }
    }

    if let Some(combined) = errors.into_iter().reduce(|mut first, next| {
        first.combine(next);
        first
    }) {
        return combined.to_compile_error();
    }

    let trait_ident = &item_trait.ident;
    let (impl_generics, _, where_clause) = item_trait.generics.split_for_impl();
    let supertrait_assertions = build_supertrait_assertions(item_trait);

    quote! {
        #[allow(unused_variables, unused_mut)]
        impl #impl_generics #trait_ident for $enum_name #where_clause {
            #(#delegate_methods)*
        }
        #(#supertrait_assertions)*
    }
}

/// 🚚 One delegating method, whose signature is the trait's own except for a
/// [`ReturnShape::FutureOutput`] method, which is re-declared `async fn .. -> T` (see
/// [`classify_return`]): `match self { $(Self::$variant(inner) => Trait::name(inner, args).await,)* }`
/// for `&self`/`&mut self`/`self` (uniform via match ergonomics — verified against real rustc, see
/// report), or `match &*self { $(Self::$variant(inner) => Trait::name(inner.clone(), args).await,)* }`
/// for `self: Arc<Self>` (every variant's inner type must itself be `Arc<Concrete>` — `inner.clone()`
/// is then the cheap refcount bump that reproduces the `Arc<Concrete>` receiver the concrete impl
/// expects).
///
/// The arm calls through the TRAIT (`Trait::name(inner, ..)`), never through method-call syntax
/// (`inner.name(..)`). Method-call syntax resolves by name against everything the variant type
/// offers, which is wrong twice over for a delegate: a variant type that implements two ports
/// sharing a method name — `ProjectionStore::get` and `BlobStore::get` on one backend, the obvious
/// shape for a single durable store — is an outright `E0034 multiple applicable items in scope`,
/// and an INHERENT method of the same name silently wins over the trait's, delegating to something
/// the closed set never promised. Naming the trait makes the call unambiguous by construction. The
/// trait must be in scope at the closing site either way: the generated `impl Trait for $enum_name`
/// already names it.
/// 📦️ An async arm awaits its variant future behind `Box::pin`, so the delegating future holds one pointer per call instead of inlining every variant's nested future layout, which bounds the compiler's layout query depth for large closed sets.
fn build_delegate_method(trait_ident: &Ident, method: &TraitItemFn) -> syn::Result<TokenStream> {
    let sig = &method.sig;
    let method_name = &sig.ident;
    let receiver_kind = classify_receiver(method_name, sig)?;
    let (arg_names, inputs) = simple_ident_params(method_name, sig)?;

    let generics = &sig.generics;
    let where_clause = &sig.generics.where_clause;
    let declared_output = &sig.output;
    let (asyncness, output) = match classify_return(method_name, sig)? {
        ReturnShape::Plain => (sig.asyncness.map(|token| quote! { #token }), quote! { #declared_output }),
        ReturnShape::FutureOutput(ty) => (Some(quote! { async }), quote! { -> #ty }),
    };
    let dot_await = asyncness.as_ref().map(|_| quote! { .await });

    let (scrutinee, pattern_binding, receiver_expr) = match receiver_kind {
        ReceiverKind::ByValue => (quote! { self }, quote! { inner }, quote! { inner }),
        ReceiverKind::ByRef => (quote! { *self }, quote! { ref inner }, quote! { inner }),
        ReceiverKind::ByMutRef => (quote! { *self }, quote! { ref mut inner }, quote! { inner }),
        ReceiverKind::Arc => (quote! { *self }, quote! { ref inner }, quote! { inner.clone() }),
    };
    let call = if dot_await.is_some() { quote! { ::std::boxed::Box::pin(#trait_ident::#method_name(#receiver_expr #(, #arg_names)*)).await } } else { quote! { #trait_ident::#method_name(#receiver_expr #(, #arg_names)*) } };

    Ok(quote! {
        #asyncness fn #method_name #generics (#inputs) #output #where_clause {
            match #scrutinee {
                $( Self::$variant(#pattern_binding) => #call, )*
            }
        }
    })
}

/// ⛓️ For every REAL supertrait bound (anything beyond the auto-marker traits `Send`/`Sync`/`Unpin`,
/// `Sized`, and lifetime bounds — those are satisfied structurally by any concrete enum whose variants
/// satisfy them, per ruling R3, and asserting them would be pointless), emits a monomorphic assertion
/// that fails to compile with the native "the trait bound `$enum_name: Bound` is not satisfied" error —
/// naming the missing bound clearly — UNLESS a `dyn_enum!` caller has already hand-written that impl for
/// the enum, in which case the assertion silently passes. This is deliberately NOT a hard block: R3
/// forbids ADDING Send/Sync bounds, but a REAL (non-auto) supertrait genuinely needs a manual impl, and
/// this only detects and reports that — never adds anything to the generated `impl Trait for $enum_name`
/// itself.
fn build_supertrait_assertions(item_trait: &ItemTrait) -> Vec<TokenStream> {
    item_trait
        .supertraits
        .iter()
        .filter_map(|bound| match bound {
            TypeParamBound::Trait(trait_bound) => {
                let last = trait_bound.path.segments.last()?;
                if matches!(last.ident.to_string().as_str(), "Send" | "Sync" | "Unpin" | "Sized") {
                    return None;
                }
                let path = &trait_bound.path;
                let assert_fn = format_ident!("__dyn_enum_requires_manual_impl_of_{}_for", last.ident);
                Some(quote! {
                    #[allow(non_snake_case, unused)]
                    const _: fn() = || {
                        fn #assert_fn<T: #path>() {}
                        #assert_fn::<$enum_name>();
                    };
                })
            }
            TypeParamBound::Lifetime(_) | TypeParamBound::PreciseCapture(_) | TypeParamBound::Verbatim(_) => None,
            _ => None,
        })
        .collect()
}

//#endregion 🔖️`#[dyn_enum]` — trait capture

//#region 🔖️`dyn_enum!` — enum closing site

/// 📥️ `dyn_enum! { #[derive(Debug)] pub enum Members: Trait { Text(TextStore), Sketch(SketchStore) } }`.
struct DynEnumInput {
    attrs: Vec<Attribute>,
    vis: Visibility,
    ident: Ident,
    trait_path: Path,
    variants: Punctuated<DynEnumVariant, Token![,]>,
}

struct DynEnumVariant {
    ident: Ident,
    ty: Type,
}

impl Parse for DynEnumInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        input.parse::<Token![enum]>()?;
        let ident: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let trait_path: Path = input.parse()?;
        let content;
        braced!(content in input);
        let variants = content.parse_terminated(DynEnumVariant::parse, Token![,])?;
        Ok(Self { attrs, vis, ident, trait_path, variants })
    }
}

impl Parse for DynEnumVariant {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let ident: Ident = input.parse()?;
        let content;
        parenthesized!(content in input);
        let ty: Type = content.parse()?;
        Ok(Self { ident, ty })
    }
}

/// ☎️ Expands the `dyn_enum!` DSL into the real `enum`, one `impl From<VariantTy>` per variant, and a
/// BARE invocation of the trait's captured `__semio_dispatch_<Name>!` macro — deliberately no `use`.
///
/// Emitting `use crate::__semio_dispatch_<Name>;` (a same-crate ABSOLUTE path) here would trip a real,
/// verified-against-rustc restriction: `error: macro-expanded 'macro_export' macros from the current
/// crate cannot be referred to by absolute paths` (rust-lang/rust#52234) — `__semio_dispatch_<Name>` is
/// exactly that (it was produced by `#[dyn_enum]`'s OWN expansion, not hand-written), and the lint fires
/// on ANY absolute-path reference to it from the SAME crate, `use` or a qualified `crate::name!(..)`
/// invocation alike. It is future-incompatible (today `warn`-level here because the workspace downgrades
/// the whole `future_incompatible` group; a future rustc makes it a hard error) and would otherwise
/// spam every one of the ~90 same-crate applications.
///
/// The fix that sidesteps it entirely: a BARE, unqualified invocation relies on ordinary `macro_rules!`
/// textual scoping instead of the crate-root/absolute-path mechanism `#[macro_export]` adds on top —
/// verified working, zero warnings, for the common case where `dyn_enum!`'s trait and its closing enum
/// share a module and the trait comes first textually (true of every family in this program: the trait
/// declaration is `#[dyn_enum]`-annotated once, upstream of every enum that closes it). Two (or more)
/// `dyn_enum!` invocations for the SAME trait in the SAME module — e.g. a real enum plus its
/// `NoMembers`-shaped empty sibling (requirement 4) — both resolve the SAME bare name without conflict
/// (unlike `use`, which cannot import one name twice — `E0252`, also verified). **Recipe**: if a
/// `dyn_enum!` call site is in a DIFFERENT module or crate than the trait declaration, write `use
/// crate::__semio_dispatch_<TraitName>;` (or `use other_crate::…`) yourself, immediately above the
/// `dyn_enum!` call — this is the one piece of cross-module/cross-crate wiring `dyn_enum!` cannot inject
/// silently, documented in `📓️terra-dyn-enum-macro-report.md`'s "applying dyn_enum: the recipe". The
/// second half of that recipe is type scope: the generated impl reproduces the trait's parameter and
/// return TYPES as literal tokens, so every one of them must resolve at the closing site — a
/// downstream crate imports them exactly as it would to hand-write the same impl. A method declared
/// `-> impl Future<Output = T> + Send` is the one signature that needs LESS: its delegate is an
/// `async fn .. -> T`, so `Future` itself never has to be in scope there.
pub fn expand_dyn_enum_call(input: TokenStream) -> syn::Result<TokenStream> {
    let parsed: DynEnumInput = syn::parse2(input)?;
    let DynEnumInput { attrs, vis, ident, trait_path, variants } = parsed;

    let variant_idents: Vec<&Ident> = variants.iter().map(|variant| &variant.ident).collect();
    let variant_types: Vec<&Type> = variants.iter().map(|variant| &variant.ty).collect();

    let enum_def = quote! {
        #(#attrs)*
        #vis enum #ident {
            #( #variant_idents(#variant_types) ),*
        }
    };

    let from_impls = variants.iter().map(|variant| {
        let variant_ident = &variant.ident;
        let ty = &variant.ty;
        quote! {
            impl ::core::convert::From<#ty> for #ident {
                fn from(value: #ty) -> Self {
                    Self::#variant_ident(value)
                }
            }
        }
    });

    let Some(trait_last) = trait_path.segments.last() else {
        return Err(syn::Error::new_spanned(&trait_path, "dyn_enum!: empty trait path"));
    };
    let macro_ident = dispatch_macro_ident(&trait_last.ident);

    Ok(quote! {
        #enum_def
        #(#from_impls)*
        #macro_ident! {
            #ident { #( #variant_idents(#variant_types) ),* }
        }
    })
}

//#endregion 🔖️`dyn_enum!` — enum closing site

//#region 🧪️Tests

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#endregion 🧪️Tests
