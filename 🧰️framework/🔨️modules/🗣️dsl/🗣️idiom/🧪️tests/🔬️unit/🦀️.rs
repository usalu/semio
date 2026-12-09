use super::*;

#[derive(Clone, Debug, PartialEq)]
struct GreetAst {
    name: String,
}

struct GreetIdiom;

impl DslIdiom for GreetIdiom {
    const LANG: &'static str = "greet";
    type Ast = GreetAst;

    fn parse(text: &str) -> Result<Self::Ast, TextError> {
        text.strip_prefix("hello ").map(|name| GreetAst { name: name.trim().to_string() }).ok_or_else(|| TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected 'hello <name>'", TextSpan::at(1, 1)))
    }

    fn print(ast: &Self::Ast) -> String {
        format!("hello {}", ast.name)
    }

    fn classify(_text: &str) -> Vec<(TokenClass, TextSpan)> {
        Vec::new()
    }
}

#[semio_framework_async_macros::async_test]
async fn dsl_idiom_round_trips_through_its_own_parse_and_print() {
    let ast = GreetIdiom::parse("hello world").expect("parse");
    assert_eq!(ast, GreetAst { name: "world".to_string() });
    assert_eq!(GreetIdiom::print(&ast), "hello world");
    assert_eq!(GreetIdiom::parse(&GreetIdiom::print(&ast)), Ok(ast), "idiom round trip law");
}

#[semio_framework_async_macros::async_test]
async fn dsl_idiom_registry_resolves_by_lang_and_canonicalizes_through_the_hooks() {
    register_idiom(hooks_for::<GreetIdiom>());
    let hooks = idiom("greet").expect("registered idiom must be found by its LANG id");
    assert_eq!(hooks.lang, "greet");
    let canonical = (hooks.canonicalize)("hello   world").expect("canonicalize");
    assert_eq!(canonical, "hello world", "canonicalize normalizes through parse -> print");
    assert!((hooks.canonicalize)("not a greeting").is_err(), "a malformed idiom body must surface the idiom's own parse error");
    assert!(idiom("never-registered-lang").is_none(), "an unregistered lang must resolve to None, never a default/error");
}

fn twin_spec(id: &'static str, lang: &'static str, canonicalize: fn(&str) -> Result<String, TextError>) -> LanguageSpec {
    LanguageSpec { id, extension: None, role: LanguageRole::Embedded, grammar: None, grammar_path: None, protocol: None, protocol_path: None, hooks: IdiomHooks { lang, canonicalize, classify: |_| Vec::new(), complete: |_, _| Vec::new() } }
}

#[semio_framework_async_macros::async_test]
async fn language_registration_identity_is_the_explicit_lang_id_never_a_function_address() {
    let first = twin_spec("identity-law", "identity-law", |text| Ok(text.to_string()));
    let twin = twin_spec("identity-law", "identity-law", |text| Ok(text.trim().to_string()));
    assert!(!std::ptr::fn_addr_eq(first.hooks.canonicalize, twin.hooks.canonicalize), "the twin hooks carry distinct function addresses");
    assert!(same_language(first, twin), "distinct addresses with the same lang id are one registration in every profile");
    assert!(register_languages(vec![first, twin]).is_ok());
    assert!(register_languages(vec![twin]).is_ok(), "a re-registration with another address does not conflict");
    let other = twin_spec("identity-law", "identity-law-other", |text| Ok(text.to_string()));
    assert!(!same_language(first, other), "a different lang id is a different registration");
    assert!(register_languages(vec![other]).is_err());
}
