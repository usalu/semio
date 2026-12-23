//! 🔁️ Mutations expansion of the dsl derive expansion: the mutations attribute parser, the derive mutations expansion, the mutations expansion with its payload law test and the relative path helper. See [`super`].

use quote::quote;
use super::{Data, DeriveInput, Fields, MutationAggregateSourceAuthority, Path, TokenStream, Type, mutation_aggregate_source_authority, mutation_group_source_authority, mutation_authority_canonical, mutation_authority_relative, mutation_authority_workspace_token, parse_macro_input, to_kebab};

//#region 🔖️Mutations
/// 🗣️ `#[mutations(snapshot = ..., diff = ..., schema = "..." [, reference = ..., reference_diff = ..., retire_cold = path])]` container
/// attrs for `#[derive(Mutations)]` — see that macro's doc. `retire_cold` names a `fn(Self)` that
/// disposes an operation owning fail-closed roots; the generated `Mutation::retire_cold` calls it.
#[derive(Default)]
#[doc(hidden)]
pub struct MutationsAttrs {
    pub(super) reference: Option<Type>,
    pub(super) reference_diff: Option<Type>,
    pub(super) snapshot: Option<Type>,
    pub(super) diff: Option<Type>,
    pub(super) schema: Option<String>,
    retire_cold: Option<syn::Path>,
    retained: Option<()>,
    pub(super) group: Option<()>,
    pub(super) grouped: Option<()>,
    order: Option<syn::Path>,
    sync_bounded: Vec<syn::Ident>,
}

// 🚫️async: E1 pure accessor consumed by external-trait/E3 proc-macro entry points — see R9
#[doc(hidden)] pub fn parse_mutations_attrs(input: &DeriveInput) -> syn::Result<MutationsAttrs> {
    let mut out = MutationsAttrs::default();
    for attr in &input.attrs {
        if !attr.path().is_ident("mutations") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("snapshot") {
                if out.snapshot.is_some() { return Err(meta.error("duplicate mutations snapshot")); }
                out.snapshot = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("diff") {
                if out.diff.is_some() { return Err(meta.error("duplicate mutations diff")); }
                out.diff = Some(meta.value()?.parse()?);
                        } else if meta.path.is_ident("reference") {
                if out.reference.is_some() { return Err(meta.error("duplicate mutations reference")); }
                out.reference = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("reference_diff") {
                if out.reference_diff.is_some() { return Err(meta.error("duplicate mutations reference_diff")); }
                out.reference_diff = Some(meta.value()?.parse()?);
} else if meta.path.is_ident("schema") {
                if out.schema.is_some() { return Err(meta.error("duplicate mutations schema")); }
                let value: syn::LitStr = meta.value()?.parse()?;
                out.schema = Some(value.value());
            } else if meta.path.is_ident("retire_cold") {
                if out.retire_cold.is_some() { return Err(meta.error("duplicate mutations retire_cold")); }
                out.retire_cold = Some(meta.value()?.parse()?);
                        } else if meta.path.is_ident("retained") {
                if out.retained.is_some() { return Err(meta.error("duplicate mutations retained")); }
                out.retained = Some(());
} else if meta.path.is_ident("group") {
                if out.group.is_some() { return Err(meta.error("duplicate mutations group")); }
                out.group = Some(());
            } else if meta.path.is_ident("grouped") {
                if out.grouped.is_some() { return Err(meta.error("duplicate mutations grouped")); }
                out.grouped = Some(());
            } else if meta.path.is_ident("order") {
                if out.order.is_some() { return Err(meta.error("duplicate mutations order")); }
                out.order = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("sync_bounded") {
                if !out.sync_bounded.is_empty() { return Err(meta.error("duplicate mutations sync_bounded")); }
                meta.parse_nested_meta(|variant| {
                    out.sync_bounded.push(variant.path.require_ident()?.clone());
                    Ok(())
                })?;
            } else { return Err(meta.error("unsupported mutations attribute")); }
            Ok(())
        })?;
        }
    if out.group.is_some() && out.grouped.is_some() {
        return Err(syn::Error::new_spanned(input, "mutations group and grouped are exclusive"));
    }
    if !out.sync_bounded.is_empty() && (out.group.is_some() || out.grouped.is_some()) {
        return Err(syn::Error::new_spanned(input, "mutations sync_bounded names leaf variants of one enum"));
    }
    if out.order.is_some() && out.grouped.is_none() {
        return Err(syn::Error::new_spanned(input, "mutations order requires a grouped root"));
    }
    if out.reference.is_some() != out.reference_diff.is_some() {
        return Err(syn::Error::new_spanned(input, "mutations reference and reference_diff must be supplied together"));
}
    Ok(out)
}

pub fn expand_derive_mutations(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let source = match input.ident.span().unwrap().local_file() {
        Some(source) => source,
        None => return syn::Error::new_spanned(&input, "Mutations requires a local source file").to_compile_error().into(),
    };
    let compiler_cwd = match std::env::current_dir() {
        Ok(path) => path,
        Err(error) => return syn::Error::new_spanned(&input, error.to_string()).to_compile_error().into(),
    };
    let group = match parse_mutations_attrs(&input) {
        Ok(attrs) => attrs.group.is_some(),
        Err(error) => return error.to_compile_error().into(),
    };
    let authority = match if group { mutation_group_source_authority(&source, &compiler_cwd) } else { mutation_aggregate_source_authority(&source, &compiler_cwd) } {
        Ok(authority) => authority,
        Err(error) => return super::source_authority::mutation_authority_refusal(&input, format!("Mutations source authority failed: {error}")),
    };
    match expand_mutations(&input, &authority) {
        Ok(expanded) => expanded.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

#[path="../🧳️retained/🦀️.rs"]
mod retained_mutations;

/// 🧯️ Refuses an aggregate whose leaves own hot values (the identifiers of the declared contract in the field types of their structs, enums and aliases) while it names no `retire_cold` disposer: the plain drop it would get aborts the process when the store retires scratch edits, a failure that otherwise shows only when a test of the built crate runs.
/// @see ../🧬️schema/🔣️retire-cold.json
fn require_retire_cold(input: &DeriveInput, authority: &MutationAggregateSourceAuthority) -> syn::Result<()> {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../🧬️schema/🔣️retire-cold.json")).map_err(|error| syn::Error::new_spanned(input, error.to_string()))?;
    let names = |key: &str| contract[key].as_array().map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect::<Vec<_>>()).unwrap_or_default();
    let (hot, skipped) = (names("hotValues"), names("excludedSegments"));
    let maximum = contract["maximumFiles"].as_u64().unwrap_or(2000) as usize;
    let mut found: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = std::collections::BTreeMap::new();
    let (mut pending, mut seen) = (vec![authority.mutation_root.clone()], 0usize);
    while let Some(directory) = pending.pop() {
        let Ok(entries) = crate::compiler_resources::read_dir(&directory) else { continue };
        for entry in entries.flatten() {
            let (path, name) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
            if skipped.contains(&name) { continue; }
            if path.is_dir() { pending.push(path); continue; }
            if path.extension().and_then(|extension| extension.to_str()) != Some("rs") || path == authority.source_path { continue; }
            seen += 1;
            if seen > maximum { break; }
            let Ok(text) = crate::compiler_resources::read_to_string(&path) else { continue };
            let Ok(tokens) = text.parse::<proc_macro2::TokenStream>() else { continue };
            let mut values = std::collections::BTreeSet::new();
            hot_in_types(tokens, &hot, &mut values);
            if values.is_empty() { continue; }
            let leaf = path.strip_prefix(&authority.mutation_root).ok().and_then(|relative| relative.components().next()).map(|component| component.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
            found.entry(leaf).or_default().extend(values);
        }
    }
    if found.is_empty() { return Ok(()); }
    let leaves = found.keys().cloned().collect::<Vec<_>>().join(", ");
    let values = found.values().flatten().cloned().collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ");
    let text = |language: &str| contract["messages"]["missing"][language].as_str().unwrap_or_default().replace("{aggregate}", &input.ident.to_string()).replace("{leaves}", &leaves).replace("{values}", &values);
    Err(syn::Error::new_spanned(input, format!("{}\n{}", text("en"), text("de"))))
}

/// 🔎️ Collects the declared hot-value identifiers that stand in a type position of the stream: the body of every `struct`, `enum` and `union` and the right side of every `type` alias, at any depth; function bodies, comments and string contents are no type positions.
fn hot_in_types(tokens: proc_macro2::TokenStream, hot: &[String], found: &mut std::collections::BTreeSet<String>) {
    use proc_macro2::{Delimiter, TokenTree};
    let list: Vec<TokenTree> = tokens.into_iter().collect();
    let mut at = 0;
    while at < list.len() {
        let item = matches!(&list[at], TokenTree::Ident(ident) if ["struct", "enum", "union", "type"].contains(&ident.to_string().as_str())) && matches!(list.get(at + 1), Some(TokenTree::Ident(_)));
        if !item {
            if let TokenTree::Group(group) = &list[at] { hot_in_types(group.stream(), hot, found); }
            at += 1;
            continue;
        }
        let alias = matches!(&list[at], TokenTree::Ident(ident) if ident == "type");
        let (mut depth, mut end, mut dash) = (0i32, at + 2, false);
        while end < list.len() {
            let stop = match &list[end] {
                TokenTree::Punct(punct) if punct.as_char() == '<' => { depth += 1; false }
                TokenTree::Punct(punct) if punct.as_char() == '>' && depth > 0 && !dash => { depth -= 1; false }
                TokenTree::Punct(punct) if depth == 0 && punct.as_char() == ';' => true,
                TokenTree::Group(group) if depth == 0 && !alias && group.delimiter() != Delimiter::Bracket => true,
                _ => false,
            };
            if stop { break; }
            dash = matches!(&list[end], TokenTree::Punct(punct) if punct.as_char() == '-');
            end += 1;
        }
        let body: proc_macro2::TokenStream = if alias { list[at + 2..end].iter().cloned().collect() } else { list.get(end).cloned().into_iter().collect() };
        hot_identifiers(body, hot, found);
        at = end + 1;
    }
}

/// 🔍️ Collects the declared hot-value identifiers of a token stream, groups included.
fn hot_identifiers(tokens: proc_macro2::TokenStream, hot: &[String], found: &mut std::collections::BTreeSet<String>) {
    for token in tokens {
        match token {
            proc_macro2::TokenTree::Ident(ident) => { let name = ident.to_string(); if hot.contains(&name) { found.insert(name); } }
            proc_macro2::TokenTree::Group(group) => hot_identifiers(group.stream(), hot, found),
            _ => {}
        }
    }
}

#[doc(hidden)]
pub fn expand_mutations(input: &DeriveInput, authority: &MutationAggregateSourceAuthority) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(input, "#[derive(Mutations)] only supports enums"));
    };
    if data.variants.is_empty() {
        return Err(syn::Error::new_spanned(input, "Mutations requires at least one concrete leaf"));
    }
    if input.attrs.iter().any(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr")) {
        return Err(syn::Error::new_spanned(input, "Mutations does not permit conditional aggregate metadata"));
    }
    let attrs = parse_mutations_attrs(input)?;
    if attrs.grouped.is_some() {
        return expand_grouped_mutations(input, authority, attrs);
    }
    if attrs.retire_cold.is_none() {
        require_retire_cold(input, authority)?;
    }
    let group = attrs.group.is_some();
    let reference = attrs.reference.zip(attrs.reference_diff);
    let retained = attrs.retained.is_some();
    let bounded = &attrs.sync_bounded;
    let sync_bounded = if bounded.is_empty() { quote! { false } } else { quote! { ::core::matches!(self, #(Self::#bounded(_))|*) } };
let retire_cold = attrs.retire_cold.map(|retire| quote! {
        fn retire_cold(self) {
            #retire(self)
        }
    });
    let (Some(snapshot_ty), Some(diff_ty), Some(schema)) = (attrs.snapshot, attrs.diff, attrs.schema) else {
        return Err(syn::Error::new_spanned(input, "#[derive(Mutations)] requires #[mutations(snapshot = YourSnapshot, diff = YourDiff, schema = \"your.doc.schema\")]"));
    };
    let (reference_ty, reference_diff_ty) = reference.as_ref().map(|(snapshot, diff)| (snapshot, diff)).unwrap_or((&snapshot_ty, &diff_ty));
    let map_error = |error: String| syn::Error::new_spanned(input, error);
    let workspace_token = mutation_authority_workspace_token(&authority.workspace_root, &authority.taxonomy_path).map_err(map_error)?;
    let mutation_root = mutation_authority_relative(&authority.workspace_root, &authority.mutation_root).map_err(map_error)?;
    let taxonomy_path = mutation_authority_relative(&authority.workspace_root, &authority.taxonomy_path).map_err(map_error)?;
    let dependency_paths = [authority.taxonomy_path.clone()];
    let dependencies = dependency_paths.iter().map(|path| crate::compiler_resources::include_path_v1(&authority.source_path, path)).collect::<Result<Vec<_>, _>>().map_err(map_error)?;
    let source_filename = &authority.source_filename;
    let descriptor_filename = &authority.descriptor_filename;
    let mutation_payload_facet = &authority.mutation_payload_facet;
    let owner_layout = if let Some(operations) = &authority.domain_operations {
        let entries = operations.iter().map(|(owner, identity)| quote! { ::protocol::MutationDomainOperation { owner: #owner, semantic_kind: #identity } });
        quote! { ::protocol::MutationOwnerLayout::DomainOperations(&[#(#entries),*]) }
    } else {
        quote! { ::protocol::MutationOwnerLayout::Flat }
    };
    let components = if authority.component_roots.is_empty() { vec![(mutation_root.clone(), authority.domain_operations.clone())] } else { authority.component_roots.clone() };
    let mut component_completeness = Vec::new();
    let component_count = components.len();
    let scopes = components.iter().enumerate().map(|(component, (root, operations))| {
        let layout = if let Some(operations) = operations {
            let entries = operations.iter().map(|(owner, identity)| quote! { ::protocol::MutationDomainOperation { owner: #owner, semantic_kind: #identity } });
            let registered = operations.len();
            component_completeness.push(quote! {
                assert!(scope_counts[#component] == #registered, "Mutations requires every explicitly registered component domain operation");
            });
            quote! { ::protocol::MutationOwnerLayout::DomainOperations(&[#(#entries),*]) }
        } else { quote! { ::protocol::MutationOwnerLayout::Flat } };
        quote! {
            match (::protocol::MutationLeafSourceScope {
                workspace_token: [#(#workspace_token),*], mutation_root: #root, owner_layout: #layout,
                taxonomy_path: #taxonomy_path, mutation_payload_facet: #mutation_payload_facet,
                source_filename: #source_filename, descriptor_filename: #descriptor_filename,
            }).validate() {
                Ok(scope) => scope,
                Err(_) => panic!("Mutations requires a valid aggregate component source scope"),
            }
        }
    }).collect::<Vec<_>>();
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let aggregate_ty = quote! { #name #ty_generics };
        let retained_dispatch = if retained { retained_mutations::expand(input,&snapshot_ty)? } else { proc_macro2::TokenStream::new() };
let mut diff_arms = Vec::new();
    let mut inverse_arms = Vec::new();
        let mut cold_foreign_source_arms = Vec::new();
let mut timestamp_arms = Vec::new();
    let mut descriptor_arms = Vec::new();
    let mut semantics_arms = Vec::new();
    let mut label_arms = Vec::new();
    let mut target_arms = Vec::new();
    let mut may_emit_foreign_steps_arms = Vec::new();
    let mut foreign_source_arms = Vec::new();
    let mut input_schema_arms = Vec::new();
    let mut inverse_rows_arms = Vec::new();
    let mut payload_value_arms = Vec::new();
    let mut with_payload_value_arms = Vec::new();
    let mut references_arms = Vec::new();
    let mut from_payload_value_arms = Vec::new();
    let mut input_schemas = Vec::new();
    let mut input_schema_documents = Vec::new();
    let mut compiled_inputs = Vec::new();
    let mut kind_consts = Vec::new();
    let mut leaf_descriptors = Vec::new();
    let mut leaf_checks = Vec::new();
    let mut conversions = Vec::new();
    let mut register_calls = Vec::new();

    for (index, variant) in data.variants.iter().enumerate() {
        let variant_ident = &variant.ident;
        let Fields::Unnamed(unnamed) = &variant.fields else {
            return Err(syn::Error::new_spanned(variant, "Mutations requires every variant to wrap exactly one direct MutationKind payload"));
        };
        if unnamed.unnamed.len() != 1 {
            return Err(syn::Error::new_spanned(variant, "Mutations requires every variant to wrap exactly one direct MutationKind payload"));
        }
        if variant.attrs.iter().chain(unnamed.unnamed[0].attrs.iter()).any(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr")) {
            return Err(syn::Error::new_spanned(variant, "Mutations does not permit conditional leaf metadata"));
        }
        let payload_ty = &unnamed.unnamed[0].ty;
        if !matches!(payload_ty, Type::Path(path) if path.qself.is_none()) {
            return Err(syn::Error::new_spanned(payload_ty, "Mutations requires a direct leaf type path"));
        }
        let expected_variant = variant_ident.to_string();
        let expected_kebab = to_kebab(&expected_variant);
        let kind = quote! { <#payload_ty as ::semio_os_command::MutationKind<#snapshot_ty, #aggregate_ty>> };
        let leaf = quote! { <#payload_ty as ::semio_os_command::MutationLeaf> };
        let cold_kind = quote! { <#payload_ty as ::semio_os_command::ColdMutationKind<#reference_ty, #aggregate_ty>> };
        diff_arms.push(quote! { Self::#variant_ident(payload) => #cold_kind::diff(payload, base) });
        inverse_arms.push(quote! { Self::#variant_ident(payload) => #cold_kind::inverse(payload, base) });
        cold_foreign_source_arms.push(quote! { Self::#variant_ident(payload) => #cold_kind::foreign_step_source(payload, base, index) });
        timestamp_arms.push(quote! { Self::#variant_ident(payload) => #kind::timestamp(payload) });
        descriptor_arms.push(quote! { Self::#variant_ident(_) => &<Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS[#index] });
        semantics_arms.push(quote! { Self::#variant_ident(_) => &#kind::SEMANTICS });
        label_arms.push(quote! { Self::#variant_ident(payload) => #kind::label(payload) });
        target_arms.push(quote! { Self::#variant_ident(payload) => #kind::target(payload) });
        references_arms.push(quote! { Self::#variant_ident(payload) => #kind::references(payload) });
        may_emit_foreign_steps_arms.push(quote! { Self::#variant_ident(payload) => #kind::may_emit_foreign_steps(payload) });
        foreign_source_arms.push(quote! { Self::#variant_ident(payload) => #kind::foreign_step_source(payload, base, index) });
        input_schema_arms.push(quote! { Self::#variant_ident(payload) => #leaf::input_schema(payload) });
        inverse_rows_arms.push(quote! { Self::#variant_ident(payload) => #leaf::inverse_rows(payload) });
        payload_value_arms.push(quote! { Self::#variant_ident(payload) => #leaf::input_value(payload) });
        with_payload_value_arms.push(quote! { Self::#variant_ident(payload) => #leaf::with_input_value(payload, value).map(Self::#variant_ident) });
        from_payload_value_arms.push(quote! { if kind == #kind::SEMANTICS.kind { return #leaf::from_input_value(value).map(Self::#variant_ident); } });
        input_schemas.push(quote! { #leaf::PAYLOAD_SCHEMA });
        input_schema_documents.push(quote! { #leaf::PAYLOAD_SCHEMA_DOCUMENTS });
        compiled_inputs.push(quote! { #leaf::COMPILED_INPUTS });
        kind_consts.push(quote! { #kind::SEMANTICS });
        leaf_descriptors.push(quote! { #leaf::DESCRIPTOR });
        leaf_checks.push(quote! { const {
            assert!(::semio_os_command::str_eq(#kind::SEMANTICS.kind, #expected_kebab), "Mutations semantic kind must match its variant");
            assert!(::semio_os_command::is_approved_verb(#kind::SEMANTICS.verb), "Mutations requires an approved semantic verb");
            assert!(::semio_os_command::str_eq(#leaf::DESCRIPTOR.aggregate_variant, #expected_variant), "Mutations descriptor variant must match its wrapped leaf");
            assert!(::semio_os_command::str_eq(#leaf::DESCRIPTOR.semantic_kind, #kind::SEMANTICS.kind), "Mutations descriptor and semantic kind must agree");
            let mut scope_index = 0;
            let mut matched = SCOPES.len();
            while scope_index < SCOPES.len() {
                if let Ok(()) = SCOPES[scope_index].validate_leaf(&#leaf::DESCRIPTOR, &#leaf::PROVENANCE) { matched = scope_index; break; }
                scope_index += 1;
            }
            assert!(matched < SCOPES.len(), "Mutations leaf source must match its aggregate workspace and declared component owner");
            matched
        } });
        conversions.push(quote! {
            impl #impl_generics ::core::convert::From<#payload_ty> for #aggregate_ty #where_clause {
                fn from(payload: #payload_ty) -> Self {
                    let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                    Self::#variant_ident(payload)
                }
            }
        });
        register_calls.push(quote! {
            ::semio_os_command::MutationDescriptor::new(
                ::protocol::SchemaId(format!("{}#{}", #schema, #kind::SEMANTICS.kind)),
                ::protocol::SchemaVersion(1),
                state_class,
                #leaf::DESCRIPTOR,
                #kind::SEMANTICS,
            )?
        });
    }

    let register_fn_ident = syn::Ident::new(&format!("register_{}_descriptors", to_kebab(&name.to_string()).replace('-', "_")), name.span());
    let cold_reference = quote! {
        impl #impl_generics ::semio_os_command::ColdMutation<#reference_ty> for #aggregate_ty #where_clause {
            type ReferenceDiff = #reference_diff_ty;
            fn diff(&self, base: &#reference_ty) -> ::semio_os_command::MutationOutcome<Self::ReferenceDiff> {
                let _ = <Self as ::semio_os_command::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#diff_arms),* }
            }
            fn inverse(&self, base: &#reference_ty) -> Result<Vec<Self>, ::semio_framework_value::ValueError> {
                let outcome = <Self as ::semio_os_command::ColdMutation<#reference_ty>>::diff(self, base);
                if !outcome.admit_inverse::<#reference_ty>(|| {
                    Ok(<Self as ::semio_os_command::ColdMutation<#reference_ty>>::foreign_step_source(self, base, 0)?.is_some())
                })? { return Ok(Vec::new()); }
                match self { #(#inverse_arms),* }
            }
            fn foreign_step_source<'a>(&'a self, base: &'a #reference_ty, index: usize) -> Result<Option<::semio_os_command::ForeignStepSource<'a>>, ::semio_framework_value::ValueError> {
                match self { #(#cold_foreign_source_arms),* }
            }
        }
    };
    let payload_law = if group { quote! {} } else { mutation_payload_law_test(name, &snapshot_ty, reference_ty, authority, &input.generics) };
    let group_helpers = group.then(|| quote! {
        impl #impl_generics #aggregate_ty #where_clause {
            #[doc(hidden)]
            pub const SEMANTIC_KINDS: &'static [::semio_os_command::SemanticDescriptor] = &[#(#kind_consts),*];
            #[doc(hidden)]
            pub fn has_kind(kind: &str) -> bool {
                Self::SEMANTIC_KINDS.iter().any(|descriptor| descriptor.kind == kind)
            }
            #[doc(hidden)]
            pub fn inverse_admitted(&self, base: &#reference_ty) -> Result<Vec<Self>, ::semio_framework_value::ValueError> {
                match self { #(#inverse_arms),* }
            }
        }
    });
    let register = (!group).then(|| quote! {
        /// 🪪️ Registers the validated leaf roster during owner startup.
        pub fn #register_fn_ident #impl_generics (
            state_class: ::semio_framework_schema_state::StateClass,
        ) -> ::core::result::Result<(), ::semio_os_command::MutationDescriptorError> #where_clause {
            let _ = <#aggregate_ty as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
            let descriptors = [#(#register_calls),*];
            ::semio_os_command::register_mutation_descriptors(descriptors)
        }
    });
    let eager_check = input.generics.params.is_empty().then(|| quote! {
        const _: () = { let _ = <#name as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS; };
    });
    Ok(quote! {
        #(const _: &str = ::core::include_str!(#dependencies);)*
        #eager_check
        #(#conversions)*

                #retained_dispatch
        #cold_reference
impl #impl_generics ::protocol::Mutation<#snapshot_ty> for #aggregate_ty #where_clause {
            type Diff = #diff_ty;
            const DESCRIPTORS: &'static [::protocol::MutationLeafDescriptor] = {
                const SCOPES: &[::protocol::ValidatedMutationLeafSourceScope] = &[#(#scopes),*];
                let mut scope_counts = [0usize; #component_count];
                #(scope_counts[#leaf_checks] += 1;)*
                #(#component_completeness)*
                const {
                    let descriptors: &'static [::protocol::MutationLeafDescriptor] = &[#(#leaf_descriptors),*];
                    match ::protocol::validate_mutation_leaf_descriptor_roster_uniqueness(#mutation_root, descriptors, #owner_layout) {
                        Ok(()) => {},
                        Err(_) => panic!("Mutations requires a unique and complete direct leaf descriptor roster"),
                    }
                };
                let descriptors: &'static [::protocol::MutationLeafDescriptor] = &[#(#leaf_descriptors),*];
                descriptors
            };
            fn descriptor(&self) -> &'static ::protocol::MutationLeafDescriptor {
                match self { #(#descriptor_arms),* }
            }
            
            fn timestamp(&self) -> Option<::protocol::HybridLogicalTimestamp> {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#timestamp_arms),* }
            }
            fn conflict_target(&self) -> Vec<String> {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#target_arms),* }
            }
            fn references(&self) -> Vec<::protocol::StoredReference> {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#references_arms),* }
            }
            fn may_emit_foreign_steps(&self) -> bool {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#may_emit_foreign_steps_arms),* }
            }
            fn foreign_step_source<'a>(&'a self, base: &'a #snapshot_ty, index: usize) -> Result<Option<::protocol::ForeignStepSource<'a>>, ::semio_framework_value::ValueError> {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#foreign_source_arms),* }
            }
            fn inverse_rows(&self) -> usize {
                match self { #(#inverse_rows_arms),* }
            }
            fn sync_bounded(&self) -> bool { #sync_bounded }
            const INPUT_SCHEMAS: &'static [&'static str] = &[#(#input_schemas),*];
            const INPUT_SCHEMA_DOCUMENTS: &'static [&'static [&'static str]] = &[#(#input_schema_documents),*];
            const COMPILED_INPUTS: &'static [Option<::protocol::CompiledMutationInputDefinitions>] = &[#(#compiled_inputs),*];
            fn input_schema(&self) -> ::core::option::Option<&'static str> {
                match self { #(#input_schema_arms),* }
            }
            fn payload_value(&self) -> ::semio_framework_value::DslValue {
                match self { #(#payload_value_arms),* }
            }
            fn with_payload_value(&self, value: ::semio_framework_value::DslValue) -> ::core::result::Result<Self, ::semio_framework_value::ValueError> {
                match self { #(#with_payload_value_arms),* }
            }
            fn from_payload_value(kind: &str, value: ::semio_framework_value::DslValue) -> ::core::result::Result<Self, ::semio_framework_value::ValueError> {
                #(#from_payload_value_arms)*
                ::core::result::Result::Err(::semio_framework_value::ValueError::new(::semio_framework_value::ValueRefusalKind::InvalidValue,::std::format!("{kind} is no leaf kind of {}", ::core::stringify!(#name))))
            }
            #retire_cold
        }

        impl #impl_generics ::semio_os_command::SemanticMutation<#snapshot_ty> for #aggregate_ty #where_clause {
            fn kinds() -> &'static [::semio_os_command::SemanticDescriptor] {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                &[#(#kind_consts),*]
            }
            fn semantics(&self) -> &'static ::semio_os_command::SemanticDescriptor {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#semantics_arms),* }
            }
            fn label(&self) -> ::semio_ui_locale::LocalizedLabel {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#label_arms),* }
            }
            fn target(&self) -> Vec<String> {
                let _ = <Self as ::protocol::Mutation<#snapshot_ty>>::DESCRIPTORS;
                match self { #(#target_arms),* }
            }
        }

        #register
        #group_helpers

        #payload_law
    })
}

/// 🧩️ Expands a root aggregate whose variants each wrap one `#[mutations(group)]` enum. Trait methods forward to the owning groups. A declared `order` selects the public order of the row-aligned tables.
fn expand_grouped_mutations(input: &DeriveInput, authority: &MutationAggregateSourceAuthority, attrs: MutationsAttrs) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(input, "#[derive(Mutations)] only supports enums"));
    };
    if !input.generics.params.is_empty() || (attrs.retained.is_some() || attrs.retire_cold.is_some()) {
        return Err(syn::Error::new_spanned(input, "grouped Mutations requires a non-generic aggregate without retained dispatch or cold retirement"));
    }
    if authority.domain_operations.is_some() || !authority.component_roots.is_empty() {
        return Err(syn::Error::new_spanned(input, "grouped Mutations requires a flat mutation collection"));
    }
    let (Some(snapshot_ty), Some(diff_ty), Some(schema)) = (attrs.snapshot, attrs.diff, attrs.schema) else {
        return Err(syn::Error::new_spanned(input, "#[derive(Mutations)] requires #[mutations(snapshot = YourSnapshot, diff = YourDiff, schema = \"your.doc.schema\")]"));
    };
    let reference = attrs.reference.zip(attrs.reference_diff);
    let (reference_ty, reference_diff_ty) = reference.as_ref().map(|(snapshot, diff)| (snapshot, diff)).unwrap_or((&snapshot_ty, &diff_ty));
    let map_error = |error: String| syn::Error::new_spanned(input, error);
    let mutation_root = mutation_authority_relative(&authority.workspace_root, &authority.mutation_root).map_err(map_error)?;
    let dependencies = [authority.taxonomy_path.clone()].iter().map(|path| crate::compiler_resources::include_path_v1(&authority.source_path, path)).collect::<Result<Vec<_>, _>>().map_err(map_error)?;
    let mut groups = Vec::new();
    for variant in &data.variants {
        let Fields::Unnamed(unnamed) = &variant.fields else {
            return Err(syn::Error::new_spanned(variant, "grouped Mutations requires every variant to wrap exactly one group enum"));
        };
        if unnamed.unnamed.len() != 1 || variant.attrs.iter().chain(unnamed.unnamed[0].attrs.iter()).any(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr")) {
            return Err(syn::Error::new_spanned(variant, "grouped Mutations requires every variant to wrap exactly one unconditional group enum"));
        }
        let ty = &unnamed.unnamed[0].ty;
        if !matches!(ty, Type::Path(path) if path.qself.is_none()) {
            return Err(syn::Error::new_spanned(ty, "grouped Mutations requires a direct group type path"));
        }
        groups.push((&variant.ident, ty));
    }
    if groups.is_empty() {
        return Err(syn::Error::new_spanned(input, "grouped Mutations requires at least one group"));
    }
    let mutation = quote! { ::protocol::Mutation<#snapshot_ty> };
    let cold = quote! { ::semio_os_command::ColdMutation<#reference_ty> };
    let semantic = quote! { ::semio_os_command::SemanticMutation<#snapshot_ty> };
    let arms = |call: &dyn Fn(&syn::Type) -> proc_macro2::TokenStream| groups.iter().map(|(variant, ty)| { let call = call(ty); quote! { Self::#variant(group) => #call } }).collect::<Vec<_>>();
    let forward = |method: proc_macro2::TokenStream, trait_path: &proc_macro2::TokenStream, args: proc_macro2::TokenStream| {
        let arms = arms(&|ty| quote! { <#ty as #trait_path>::#method(group #args) });
        quote! { match self { #(#arms),* } }
    };
    let conversions = groups.iter().map(|(variant, ty)| quote! {
        impl ::core::convert::From<#ty> for #name {
            fn from(group: #ty) -> Self { Self::#variant(group) }
        }
    });
    let order = attrs.order;
    let concat = |parts: &[proc_macro2::TokenStream], element: proc_macro2::TokenStream, fill: proc_macro2::TokenStream, ordered: bool| {
        let rows = if ordered && order.is_some() {
            quote! {{
                const ORDERED: [#element; LEN] = {
                    let mut output = ALL;
                    let mut index = 0;
                    while index < LEN {
                        output[index] = ALL[<#name>::MUTATION_GROUP_ORDER[index]];
                        index += 1;
                    }
                    output
                };
                &ORDERED
            }}
        } else {
            quote! { &ALL }
        };
        quote! {{
            const LEN: usize = 0 #(+ #parts.len())*;
            const ALL: [#element; LEN] = ::semio_os_command::concat_const_slices::<#element, LEN>(&[#(#parts),*], #fill);
            #rows
        }}
    };
    let table = |table: proc_macro2::TokenStream, element, fill, ordered| {
        let parts = groups.iter().map(|(_, ty)| quote! { <#ty as #mutation>::#table }).collect::<Vec<_>>();
        concat(&parts, element, fill, ordered)
    };
    let first_group = groups[0].1;
    let descriptor_table = |ordered| table(quote! { DESCRIPTORS }, quote! { ::protocol::MutationLeafDescriptor }, quote! { <#first_group as #mutation>::DESCRIPTORS[0] }, ordered);
    let descriptors = descriptor_table(true);
    let ordering = order.as_ref().map(|order| grouped_mutation_order(name, order, descriptor_table(false)));
    let input_schemas = table(quote! { INPUT_SCHEMAS }, quote! { &'static str }, quote! { "" }, true);
    let input_schema_documents = table(quote! { INPUT_SCHEMA_DOCUMENTS }, quote! { &'static [&'static str] }, quote! { &[] }, true);
    let compiled_inputs = table(quote! { COMPILED_INPUTS }, quote! { ::core::option::Option<::protocol::CompiledMutationInputDefinitions> }, quote! { ::core::option::Option::None }, true);
    let kind_parts = groups.iter().map(|(_, ty)| quote! { <#ty>::SEMANTIC_KINDS }).collect::<Vec<_>>();
    let semantic_kinds = concat(&kind_parts, quote! { ::semio_os_command::SemanticDescriptor }, quote! { <#first_group>::SEMANTIC_KINDS[0] }, true);
    let owner_layout = quote! { ::protocol::MutationOwnerLayout::Flat };
    let diff_arms = arms(&|ty| quote! { <#ty as #cold>::diff(group, base) });
    let foreign_cold_arms = arms(&|ty| quote! { <#ty as #cold>::foreign_step_source(group, base, index) });
    let inverse_arms = groups.iter().map(|(variant, _)| quote! { Self::#variant(group) => group.inverse_admitted(base).map(|rows| rows.into_iter().map(Self::#variant).collect()) });
    let descriptor_arms = arms(&|ty| quote! { <#ty as #mutation>::descriptor(group) });
    let timestamp = forward(quote! { timestamp }, &mutation, quote! {});
    let conflict_target = forward(quote! { conflict_target }, &mutation, quote! {});
    let may_emit = forward(quote! { may_emit_foreign_steps }, &mutation, quote! {});
    let references = forward(quote! { references }, &mutation, quote! {});
    let foreign = forward(quote! { foreign_step_source }, &mutation, quote! { , base, index });
    let inverse_rows = forward(quote! { inverse_rows }, &mutation, quote! {});
    let input_schema = forward(quote! { input_schema }, &mutation, quote! {});
    let payload_value = forward(quote! { payload_value }, &mutation, quote! {});
    let retire = forward(quote! { retire_cold }, &mutation, quote! {});
    let semantics = forward(quote! { semantics }, &semantic, quote! {});
    let label = forward(quote! { label }, &semantic, quote! {});
    let target = forward(quote! { target }, &semantic, quote! {});
    let with_payload_arms = groups.iter().map(|(variant, ty)| quote! { Self::#variant(group) => <#ty as #mutation>::with_payload_value(group, value).map(Self::#variant) });
    let from_payload_arms = groups.iter().map(|(variant, ty)| quote! { if <#ty>::has_kind(kind) { return <#ty as #mutation>::from_payload_value(kind, value).map(Self::#variant); } });
    let register_fn_ident = syn::Ident::new(&format!("register_{}_descriptors", to_kebab(&name.to_string()).replace('-', "_")), name.span());
    let payload_law = mutation_payload_law_test(name, &snapshot_ty, reference_ty, authority, &input.generics);
    Ok(quote! {
        #(const _: &str = ::core::include_str!(#dependencies);)*
        const _: () = { let _ = <#name as #mutation>::DESCRIPTORS; };
        #(#conversions)*
        #ordering

        impl #cold for #name {
            type ReferenceDiff = #reference_diff_ty;
            fn diff(&self, base: &#reference_ty) -> ::semio_os_command::MutationOutcome<Self::ReferenceDiff> {
                match self { #(#diff_arms),* }
            }
            fn inverse(&self, base: &#reference_ty) -> Result<Vec<Self>, ::semio_framework_value::ValueError> {
                let outcome = <Self as #cold>::diff(self, base);
                if !outcome.admit_inverse::<#reference_ty>(|| {
                    Ok(<Self as #cold>::foreign_step_source(self, base, 0)?.is_some())
                })? { return Ok(Vec::new()); }
                match self { #(#inverse_arms),* }
            }
            fn foreign_step_source<'a>(&'a self, base: &'a #reference_ty, index: usize) -> Result<Option<::semio_os_command::ForeignStepSource<'a>>, ::semio_framework_value::ValueError> {
                match self { #(#foreign_cold_arms),* }
            }
        }

        impl #mutation for #name {
            type Diff = #diff_ty;
            const DESCRIPTORS: &'static [::protocol::MutationLeafDescriptor] = {
                const ROSTER: &'static [::protocol::MutationLeafDescriptor] = #descriptors;
                match ::protocol::validate_mutation_leaf_descriptor_roster_uniqueness(#mutation_root, ROSTER, #owner_layout) {
                    Ok(()) => {},
                    Err(_) => panic!("Mutations requires a unique direct leaf descriptor roster across its groups"),
                }
                ROSTER
            };
            fn descriptor(&self) -> &'static ::protocol::MutationLeafDescriptor {
                match self { #(#descriptor_arms),* }
            }
            fn timestamp(&self) -> Option<::protocol::HybridLogicalTimestamp> { #timestamp }
            fn conflict_target(&self) -> Vec<String> { #conflict_target }
            fn references(&self) -> Vec<::protocol::StoredReference> { #references }
            fn may_emit_foreign_steps(&self) -> bool { #may_emit }
            fn foreign_step_source<'a>(&'a self, base: &'a #snapshot_ty, index: usize) -> Result<Option<::protocol::ForeignStepSource<'a>>, ::semio_framework_value::ValueError> { #foreign }
            fn inverse_rows(&self) -> usize { #inverse_rows }
            const INPUT_SCHEMAS: &'static [&'static str] = #input_schemas;
            const INPUT_SCHEMA_DOCUMENTS: &'static [&'static [&'static str]] = #input_schema_documents;
            const COMPILED_INPUTS: &'static [Option<::protocol::CompiledMutationInputDefinitions>] = #compiled_inputs;
            fn input_schema(&self) -> ::core::option::Option<&'static str> { #input_schema }
            fn payload_value(&self) -> ::semio_framework_value::DslValue { #payload_value }
            fn with_payload_value(&self, value: ::semio_framework_value::DslValue) -> ::core::result::Result<Self, ::semio_framework_value::ValueError> {
                match self { #(#with_payload_arms),* }
            }
            fn from_payload_value(kind: &str, value: ::semio_framework_value::DslValue) -> ::core::result::Result<Self, ::semio_framework_value::ValueError> {
                #(#from_payload_arms)*
                ::core::result::Result::Err(::semio_framework_value::ValueError::new(::semio_framework_value::ValueRefusalKind::InvalidValue, ::std::format!("{kind} is no leaf kind of {}", ::core::stringify!(#name))))
            }
            fn retire_cold(self) { #retire }
        }

        impl #semantic for #name {
            fn kinds() -> &'static [::semio_os_command::SemanticDescriptor] {
                #semantic_kinds
            }
            fn semantics(&self) -> &'static ::semio_os_command::SemanticDescriptor { #semantics }
            fn label(&self) -> ::semio_ui_locale::LocalizedLabel { #label }
            fn target(&self) -> Vec<String> { #target }
        }

        /// 🪪️ Registers the validated leaf roster during owner startup.
        pub fn #register_fn_ident(state_class: ::semio_framework_schema_state::StateClass) -> ::core::result::Result<(), ::semio_os_command::MutationDescriptorError> {
            let descriptors = <#name as #mutation>::DESCRIPTORS.iter().zip(<#name as #semantic>::kinds()).map(|(leaf, semantics)| ::semio_os_command::MutationDescriptor::new(
                ::protocol::SchemaId(format!("{}#{}", #schema, semantics.kind)),
                ::protocol::SchemaVersion(1),
                state_class,
                *leaf,
                *semantics,
            )).collect::<::core::result::Result<::std::vec::Vec<_>, _>>()?;
            ::semio_os_command::register_mutation_descriptors(descriptors)
        }

        #payload_law
    })
}

/// 🧭️ Validates and builds a single compile-time permutation from the authored kind roster.
fn grouped_mutation_order(name: &syn::Ident, order: &syn::Path, descriptors: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    quote! {
        impl #name {
            const MUTATION_GROUP_ORDER: [usize; (#order).len()] = {
                const AUTHORED: &[&str] = #order;
                const DESCRIPTORS: &[::protocol::MutationLeafDescriptor] = #descriptors;
                const CAPACITY: usize = (2 * AUTHORED.len()).next_power_of_two();
                const EMPTY: usize = usize::MAX;

                const fn bucket(kind: &str) -> usize {
                    let bytes = kind.as_bytes();
                    let mut hash = 2166136261u32;
                    let mut index = 0;
                    while index < bytes.len() {
                        hash = (hash ^ bytes[index] as u32).wrapping_mul(16777619);
                        index += 1;
                    }
                    hash as usize % CAPACITY
                }

                assert!(DESCRIPTORS.len() == AUTHORED.len(), "ordered Mutations requires one kind per group leaf");
                let mut buckets = [EMPTY; CAPACITY];
                let mut index = 0;
                while index < DESCRIPTORS.len() {
                    let mut position = bucket(DESCRIPTORS[index].semantic_kind);
                    while buckets[position] != EMPTY {
                        position = (position + 1) % CAPACITY;
                    }
                    buckets[position] = index;
                    index += 1;
                }
                let mut order = [EMPTY; AUTHORED.len()];
                let mut used = [false; AUTHORED.len()];
                index = 0;
                while index < AUTHORED.len() {
                    let mut position = bucket(AUTHORED[index]);
                    loop {
                        let row = buckets[position];
                        assert!(row != EMPTY, "ordered Mutations names an unknown kind");
                        let left = DESCRIPTORS[row].semantic_kind.as_bytes();
                        let right = AUTHORED[index].as_bytes();
                        if left.len() == right.len() {
                            let mut byte = 0;
                            while byte < left.len() && left[byte] == right[byte] { byte += 1; }
                            if byte == left.len() {
                                assert!(!used[row], "ordered Mutations repeats a kind");
                                used[row] = true;
                                order[index] = row;
                                break;
                            }
                        }
                        position = (position + 1) % CAPACITY;
                    }
                    index += 1;
                }
                order
            };
        }
    }
}

/// ⚖️ The `#[cfg(test)]` editable-payload law `#[derive(Mutations)]` emits for a non-generic aggregate: every leaf publishes one
/// payload schema (`::protocol::mutation_input_schema_failures`), and every committed fixture under the
/// aggregate's owner directory (the one holding its `🧬️schema`) that decodes as the aggregate and, when the aggregate's own file
/// defines a top-level `demo_mutation_cases() -> Vec<Aggregate>`, every demo case is labelled in every locale
/// (`mutation_label_failures`) and rebuilds itself from its own editable payload or, when inert, refuses to
/// (`mutation_payload_round_trip_failures`), every operation answers its schema-declared inverse rows and every `perTarget` leaf
/// is admitted at the one-item ceiling and refused past it as `mutation.too-large` (`mutation_inverse_rows_declaration_failures`),
/// and every fixture case's inverse fits the leaf's declared rows
/// (`mutation_inverse_rows_failures`, design §20.5) — walked over every subset of the owner's standard, since a subset's
/// fixtures replay through the aggregate too. Nothing is emitted when the owner directory cannot be addressed from the
/// compiling crate.
fn mutation_payload_law_test(name: &syn::Ident, snapshot_ty: &Type, reference_ty: &Type, authority: &MutationAggregateSourceAuthority, generics: &syn::Generics) -> proc_macro2::TokenStream {
    if !generics.params.is_empty() {
        return quote! {};
    }
    let parent = authority.mutation_root.parent();
    let owner = match parent {
        Some(schema) if schema.file_name().and_then(|segment| segment.to_str()) == Some("🧬️schema") => schema.parent(),
        other => other,
    };
    let (Some(owner), Ok(manifest)) = (owner, std::env::var("CARGO_MANIFEST_DIR")) else { return quote! {} };
    let Some(relative) = mutation_relative_path(Path::new(&manifest), owner) else { return quote! {} };
    let subsets = owner.parent().filter(|subsets| subsets.file_name().and_then(|segment| segment.to_str()) == Some("🪆️subsets")).unwrap_or(owner);
    let Some(footprint_relative) = mutation_relative_path(Path::new(&manifest), subsets) else { return quote! {} };
    let Some(workspace_relative) = mutation_relative_path(Path::new(&manifest), &authority.workspace_root) else { return quote! {} };
    let descriptor_filename = &authority.descriptor_filename;
    let source = crate::compiler_resources::read_to_string(authority.mutation_root.join(&authority.source_filename)).unwrap_or_default();
    let signature = format!("demo_mutation_cases() -> Vec<{name}>");
    let demo_cases = source.lines().any(|line| ["fn ", "pub fn ", "pub(crate) fn "].iter().any(|prefix| line.strip_prefix(prefix).is_some_and(|rest| rest.starts_with(&signature)))).then(|| quote! { ops.extend(demo_mutation_cases()); });
    let test_ident = syn::Ident::new(&format!("semio_payload_law_{}", to_kebab(&name.to_string()).replace('-', "_")), name.span());
    quote! {
        #[cfg(test)]
        #[test]
        fn #test_ident() {
            let root = ::std::path::Path::new(::core::env!("CARGO_MANIFEST_DIR")).join(#relative);
            let (mut ops, _) = ::semio_os_command::mutation_fixture_ops::<#name>(&root);
            #demo_cases
            let count = ops.len();
            let mut failures = ::semio_os_command::mutation_input_schema_failures::<#snapshot_ty, #name>();
            failures.extend(::semio_os_command::mutation_descriptor_roster_failures::<#snapshot_ty, #name>(&::std::path::Path::new(::core::env!("CARGO_MANIFEST_DIR")).join(#workspace_relative), #descriptor_filename));
            failures.extend(::semio_os_command::mutation_label_failures::<#snapshot_ty, #name>(&ops));
            failures.extend(::semio_os_store_one_item::mutation_inverse_rows_declaration_failures::<#snapshot_ty, #name>(&ops));
            failures.extend(::semio_os_command::mutation_payload_round_trip_failures::<#snapshot_ty, #name>(ops));
            let (footprint_failures, cases) = ::semio_os_command::fold::mutation_inverse_rows_failures::<#snapshot_ty, #reference_ty, #name>(&::std::path::Path::new(::core::env!("CARGO_MANIFEST_DIR")).join(#footprint_relative));
            failures.extend(footprint_failures);
            assert!(failures.is_empty(), "{} breaches of the editable-payload and fold-footprint laws over {} {} operations and {} fixture cases: {:#?}", failures.len(), count, ::core::stringify!(#name), cases, failures);
        }
    }
}

/// 🧭️ `to` relative to `from` (both canonical), in `/` segments — `None` when they share no root or a segment is not UTF-8.
fn mutation_relative_path(from: &Path, to: &Path) -> Option<String> {
    let (from, to) = (mutation_authority_canonical(from).ok()?, mutation_authority_canonical(to).ok()?);
    let (from, to): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let shared = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    if shared == 0 {
        return None;
    }
    let mut segments: Vec<String> = std::iter::repeat_n("..".to_string(), from.len() - shared).collect();
    for component in &to[shared..] {
        segments.push(component.as_os_str().to_str()?.to_string());
    }
    Some(segments.join("/"))
}
//#endregion 🔖️Mutations

#[cfg(test)]
mod retire_cold_laws {
    use super::hot_in_types;

    /// 🧪️ Every case of the shared table (read by the TypeScript check and an independent Python recomputation too) finds exactly its hot values in type positions.
    #[test]
    fn hot_values_stand_in_type_positions_exactly_as_the_shared_table_says() {
        let table: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔬️retire-cold/🔣️.json")).expect("the shared table parses");
        let names = |value: &serde_json::Value| value.as_array().expect("an array").iter().map(|row| row.as_str().expect("a string").to_owned()).collect::<Vec<_>>();
        let hot = names(&table["hotValues"]);
        for case in table["cases"].as_array().expect("cases") {
            let mut found = std::collections::BTreeSet::new();
            hot_in_types(case["source"].as_str().expect("source").parse().expect("tokens"), &hot, &mut found);
            assert_eq!(found.into_iter().collect::<Vec<_>>(), names(&case["found"]), "{}", case["name"]);
        }
    }
}
