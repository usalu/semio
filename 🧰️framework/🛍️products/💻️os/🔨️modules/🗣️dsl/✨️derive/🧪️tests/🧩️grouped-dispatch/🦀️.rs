//! 🧩️ Grouped aggregate dispatch forwards every method to one group per variant and agrees with the portable contract and the independent syn syntax tree.
use super::*;

fn grouped_tokens(case: &serde_json::Value, authority: &MutationAggregateSourceAuthority) -> proc_macro2::TokenStream {
    let snapshot = case["snapshot"].as_str().unwrap();
    let diff = case["diff"].as_str().unwrap();
    let reference = case["reference"].as_str().map(|reference| format!(", reference = {reference}, reference_diff = {}", case["referenceDiff"].as_str().unwrap())).unwrap_or_default();
    let order = case["order"].as_str().map(|order| format!(", order = {order}")).unwrap_or_default();
    let variants = case["groups"].as_array().unwrap().iter().map(|group| format!("{}({})", group["variant"].as_str().unwrap(), group["type"].as_str().unwrap())).collect::<Vec<_>>().join(",");
    let input: DeriveInput = syn::parse_str(&format!(r#"#[mutations(snapshot = {snapshot}, diff = {diff}, schema = "probe", grouped{reference}{order})] enum Ops {{ {variants} }}"#)).unwrap();
    expand_mutations(&input, authority).unwrap()
}

fn implementation<'a>(syntax: &'a syn::File, trait_name: &str) -> &'a syn::ItemImpl {
    syntax.items.iter().find_map(|item| match item { syn::Item::Impl(item) if item.trait_.as_ref().is_some_and(|(_, path, _)| path.segments.last().unwrap().ident == trait_name) => Some(item), _ => None }).unwrap()
}

#[test]
fn grouped_dispatch_forwards_one_arm_per_group() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧩️grouped-dispatch/🔣️.json")).unwrap();
    let (workspace, cwd, leaf) = mutation_source_authority_tests::materialize("valid", &mutation_source_authority_tests::fixture());
    let source = leaf.parent().unwrap().parent().unwrap().join("🦀️.rs");
    fs::write(&source, "pub enum Probe {}").unwrap();
    let authority = mutation_aggregate_source_authority(&source, &cwd).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let tokens = grouped_tokens(case, &authority);
        let syntax: syn::File = syn::parse2(tokens.clone()).unwrap();
        let expected = &case["expected"];
        let groups = case["groups"].as_array().unwrap();
        for (trait_name, methods) in [("Mutation", "mutationMethods"), ("SemanticMutation", "semanticMethods")] {
            let implementation = implementation(&syntax, trait_name);
            for method in expected[methods].as_array().unwrap() {
                let method = method.as_str().unwrap();
                let function = implementation.items.iter().find_map(|item| match item { syn::ImplItem::Fn(item) if item.sig.ident == method => Some(item), _ => None }).unwrap();
                let rendered = quote!(#function).to_string();
                assert_eq!(rendered.matches("Self ::").count(), groups.len(), "{} {method} must hold one arm per group", case["name"]);
                for group in groups {
                    assert!(rendered.replace(' ', "").contains(group["type"].as_str().unwrap()), "{} {method} must forward to {}", case["name"], group["type"]);
                }
            }
        }
        let cold = implementation(&syntax, "ColdMutation");
        let diff = cold.items.iter().find_map(|item| match item { syn::ImplItem::Fn(item) if item.sig.ident == "diff" => Some(item), _ => None }).unwrap();
        let Some(syn::Stmt::Expr(syn::Expr::Match(dispatch), _)) = diff.block.stmts.last() else { panic!("cold diff must dispatch by group") };
        assert_eq!(dispatch.arms.len(), expected["coldArms"].as_u64().unwrap() as usize);
        let mutation = implementation(&syntax, "Mutation");
        for table in expected["tables"].as_array().unwrap() {
            let table = table.as_str().unwrap();
            let constant = mutation.items.iter().find_map(|item| match item { syn::ImplItem::Const(item) if item.ident == table => Some(item), _ => None }).unwrap();
            let rendered = quote!(#constant).to_string();
            assert!(rendered.contains("concat_const_slices"), "{} {table} must concatenate the group tables", case["name"]);
            assert_eq!(rendered.contains("MUTATION_GROUP_ORDER"), case["order"].is_string());
            for group in groups {
                assert!(rendered.replace(' ', "").contains(group["type"].as_str().unwrap()));
            }
        }
        let conversions = syntax.items.iter().filter(|item| matches!(item, syn::Item::Impl(item) if item.trait_.as_ref().is_some_and(|(_, path, _)| path.segments.last().unwrap().ident == "From"))).count();
        assert_eq!(conversions, expected["conversions"].as_u64().unwrap() as usize);
        let expanded = tokens.to_string();
        if let Some(order) = case["order"].as_str() {
            let semantic = implementation(&syntax, "SemanticMutation");
            assert!(quote!(#semantic).to_string().contains("MUTATION_GROUP_ORDER"));
            assert!(expanded.contains(order));
        }
        for leaf in expected["leafNamesAbsent"].as_array().unwrap() {
            assert!(!expanded.contains(leaf.as_str().unwrap()), "{} grouped dispatch must not name leaf {leaf}", case["name"]);
        }
        assert_eq!(expanded.matches("admit_inverse").count(), 1);
    }
    fs::remove_dir_all(workspace).unwrap();
}

#[test]
fn group_attributes_are_exclusive_and_require_an_enum() {
    let input: DeriveInput = syn::parse_str(r#"#[mutations(snapshot = S, diff = D, schema = "probe", group, grouped)] enum Ops { A(a::A) }"#).unwrap();
    assert!(parse_mutations_attrs(&input).is_err());
    let input: DeriveInput = syn::parse_str(r#"#[mutations(snapshot = S, diff = D, schema = "probe", grouped)] enum Ops { A(a::A) }"#).unwrap();
    assert!(parse_mutations_attrs(&input).unwrap().grouped.is_some());
    let input: DeriveInput = syn::parse_str(r#"#[mutations(snapshot = S, diff = D, schema = "probe", order = KINDS)] enum Ops { A(a::A) }"#).unwrap();
    assert!(parse_mutations_attrs(&input).is_err());
}
