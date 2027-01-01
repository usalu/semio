//! 🧪️ Language-neutral vectors, the independent conformance suite and seeded random inputs.
use semio_framework_value_derive::FromValue;
use semio_s_trinity_port_graph_rewriting::{from_json_str, BinaryOperator as Binary, Edge, JsonMemberPolicy, MatchSearch, Node, PatternEdge, PatternGraph, PatternNode, PortGraph, Rule};
use semio_s_trinity_rewriting_expression::*;
use serde_json::{json, Value as Json};

fn vectors() -> Json {
    serde_json::from_str(include_str!("../🧫️vectors/🔣️.json")).unwrap()
}

fn cases(value: &Json) -> &Vec<Json> {
    let cases = value.as_array().unwrap();
    assert!(!cases.is_empty());
    cases
}

fn text(value: &Json) -> String {
    match value {
        Json::String(text) => text.clone(),
        parts => cases(parts).iter().map(|part| part[0].as_str().unwrap().repeat(part[1].as_u64().unwrap() as usize)).collect(),
    }
}

fn read<T: semio_framework_value::FromValue>(value: &Json) -> T {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{value}: {error:?}"))
}

fn number(value: &Json) -> usize {
    value.as_u64().unwrap() as usize
}

#[test]
fn trees_and_operator_pairs_match_the_oracle() {
    let vectors = vectors();
    for case in cases(&vectors["trees"]).iter().chain(cases(&vectors["pairs"])) {
        let source = text(&case["text"]);
        match &case["tree"] {
            Json::Null => assert!(parse(&source).is_err(), "{source}"),
            tree => {
                let parsed = parse(&source).unwrap_or_else(|error| panic!("{source}: {error:?}"));
                assert_eq!(parsed, read::<Expression>(tree), "{source}");
                assert_eq!(parse(&print(&parsed).unwrap()), Ok(parsed), "{source}");
            }
        }
    }
}

#[test]
fn errors_carry_their_code_and_span() {
    for case in cases(&vectors()["errors"]) {
        let source = text(&case["text"]);
        let error = parse(&source).expect_err(&source);
        assert_eq!((error.code.name(), error.start, error.end), (case["code"].as_str().unwrap(), number(&case["start"]), number(&case["end"])), "{:?}", source.chars().take(60).collect::<String>());
    }
}

#[test]
fn texts_at_the_limits_parse() {
    for case in cases(&vectors()["limits"]) {
        let source = text(&case["text"]);
        assert!(parse(&source).is_ok(), "{:?}: {:?}", source.chars().take(60).collect::<String>(), parse(&source));
    }
}

#[test]
fn printing_is_canonical() {
    for case in cases(&vectors()["print"]) {
        let source = text(&case["text"]);
        let parsed = parse(&source).unwrap_or_else(|error| panic!("{source}: {error:?}"));
        assert_eq!(print(&parsed).unwrap(), case["canonical"].as_str().unwrap(), "{source}");
        assert_eq!(parse(&print(&parsed).unwrap()), Ok(parsed), "{source}");
    }
}

#[test]
fn exact_integer_literals_and_print_diagnostics() {
    let vectors: Json = serde_json::from_str(include_str!("../🧫️vectors/integer.json")).unwrap();
    for case in cases(&vectors) {
        let source = text(&case["text"]);
        let parsed = parse(&source).unwrap();
        match (&parsed, case["kind"].as_str().unwrap()) {
            (Expression::Literal(PropertyValue::Number(_)), "number") | (Expression::Literal(PropertyValue::Integer(_)), "integer") => {},
            _ => panic!("{source}: {parsed:?}"),
        }
        let canonical = print(&parsed).unwrap();
        assert_eq!(canonical, text(&case["canonical"]));
        assert_eq!(parse(&canonical), Ok(parsed));
    }
    for (value, error) in [
        (PropertyValue::Bytes(vec![1]), PrintError::Bytes),
        (PropertyValue::Ref("ref".into()), PrintError::Reference),
        (PropertyValue::Integer("1".into()), PrintError::Integer),
        (PropertyValue::Number(f64::INFINITY), PrintError::NonFiniteNumber),
    ] {
        assert_eq!(print(&Expression::Literal(value)), Err(error));
    }
    let positive = Expression::Literal(PropertyValue::integer("9007199254740993").unwrap());
    let unary = Expression::Unary { operator: UnaryOperator::Negate, operand: Box::new(positive) };
    assert_eq!(parse(&print(&unary).unwrap()), Ok(unary));
    assert_eq!(parse_number(" +9007199254740993 "), PropertyValue::integer("9007199254740993"));
    assert_eq!(parse_number("-9007199254740993"), PropertyValue::integer("-9007199254740993"));
    for invalid in ["", "+ 1", "1 + 2", "1e309", "true", "--1"] {
        assert_eq!(parse_number(invalid), None, "{invalid}");
    }
}

#[test]
fn renaming_keeps_the_formatting() {
    let vectors = vectors();
    let field = |case: &Json, name: &str| text(&case[name]);
    for case in cases(&vectors["rename"]) {
        assert_eq!(rename(&field(case, "text"), &field(case, "from"), &field(case, "to")), Ok(field(case, "result")), "{case}");
    }
    for case in cases(&vectors["renameErrors"]) {
        let error = rename(&field(case, "text"), &field(case, "from"), &field(case, "to")).unwrap_err();
        assert_eq!((error.code.name(), error.start, error.end), (case["code"].as_str().unwrap(), number(&case["start"]), number(&case["end"])));
    }
}

#[test]
fn tokens_classify_also_unfinished_text() {
    for case in cases(&vectors()["tokens"]) {
        let source = text(&case["text"]);
        let found: Vec<Json> = tokens(&source).iter().map(|span| json!([format!("{:?}", span.kind).to_lowercase(), span.start, span.end])).collect();
        assert_eq!(Json::from(found), case["tokens"], "{source}");
    }
}

#[test]
fn suggestions_follow_the_cursor() {
    let vectors = vectors();
    let strings = |value: &Json| value.as_array().into_iter().flatten().map(|item| item.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let name = |value: &Json| value["name"].as_str().unwrap().to_string();
    let kind = |value: &Json| value["kind"].as_str().map(str::to_string);
    let scope = Scope {
        variables: cases(&vectors["scope"]["variables"])
            .iter()
            .map(|variable| Variable {
                name: name(variable),
                kind: kind(variable),
                edge: variable["edge"].as_bool().unwrap_or_default(),
                properties: strings(&variable["properties"]),
                ports: variable["ports"].as_array().into_iter().flatten().map(|port| Port { name: name(port), properties: strings(&port["properties"]) }).collect(),
            })
            .collect(),
        parameters: cases(&vectors["scope"]["parameters"]).iter().map(|parameter| Parameter { name: name(parameter), kind: kind(parameter) }).collect(),
    };
    for case in cases(&vectors["suggest"]) {
        let source = text(&case["text"]);
        let found = suggest(&source, number(&case["offset"]), &scope);
        assert_eq!(found.iter().map(|suggestion| suggestion.insert.clone()).collect::<Vec<_>>(), strings(&case["inserts"]), "{case}");
        for suggestion in found {
            assert_eq!((suggestion.start, suggestion.end), (number(&case["start"]), number(&case["end"])), "{case}");
        }
    }
}

fn holds(graph: &PortGraph, rule: &Rule, bindings: &semio_s_trinity_port_graph_rewriting::Properties, wanted: &[(&str, &str)]) -> bool {
    let mut search = MatchSearch::new(rule, bindings).unwrap_or_else(|found| panic!("{found:?}"));
    while search.advance(graph, 1024).is_pending() {}
    search.matches().iter().any(|found| wanted.iter().all(|(var, id)| found.nodes[*var] == *id))
}

fn equals(rule: &Rule, source: &str, value: &Json) -> Rule {
    let expression = parse(source).unwrap_or_else(|error| panic!("{source}: {error:?}"));
    let expected = Expression::Literal(read(value));
    Rule { condition: Some(Expression::Binary { operator: Binary::Equal, left: Box::new(expression), right: Box::new(expected) }), ..rule.clone() }
}

#[test]
fn values_match_the_oracle() {
    let graph = PortGraph::from_parts(vec![Node { id: "a".into(), ..Default::default() }], Vec::new()).unwrap();
    let rule = Rule { left: PatternGraph { nodes: vec![PatternNode { var: "a".into(), ..Default::default() }], edges: Vec::new() }, right: PatternGraph { nodes: vec![PatternNode { var: "a".into(), ..Default::default() }], edges: Vec::new() }, ..Default::default() };
    for case in cases(&vectors()["values"]) {
        let source = text(&case["text"]);
        assert!(holds(&graph, &equals(&rule, &source, &case["value"]), &Default::default(), &[("a", "a")]), "{case}");
    }
}

#[test]
fn conformance_values_hold() {
    let suite = serde_json::from_str::<Json>(include_str!("../🧫️vectors/values.json")).unwrap();
    let nodes = cases(&suite["graph"]["nodes"]).iter().map(read::<Node>).collect();
    let edges: Vec<Edge> = cases(&suite["graph"]["edges"]).iter().map(read::<Edge>).collect();
    let graph = PortGraph::from_parts(nodes, edges).unwrap();
    let bound = |group: &str| suite["match"][group].as_object().unwrap().clone();
    let pattern = PatternGraph {
        nodes: bound("nodes").keys().map(|var| PatternNode { var: var.clone(), ..Default::default() }).collect(),
        edges: bound("edges").keys().map(|var| PatternEdge { var: var.clone(), source: read(&json!({"node": "x"})), target: read(&json!({"node": "y"})), directed: true, ..Default::default() }).collect(),
    };
    let rule = Rule { left: pattern.clone(), right: pattern, ..Default::default() };
    let ids = bound("nodes");
    let wanted: Vec<(&str, &str)> = ids.iter().map(|(var, id)| (var.as_str(), id.as_str().unwrap())).collect();
    for case in cases(&suite["vectors"]) {
        let source = case["text"].as_str().unwrap();
        assert!(holds(&graph, &equals(&rule, source, &case["value"]), &read(&suite["bindings"]), &wanted), "{case}");
        let parsed = parse(source).unwrap();
        assert_eq!(parse(&print(&parsed).unwrap()), Ok(parsed), "{source}");
    }
}

#[derive(FromValue)]
struct Syntax {
    accept: Vec<Accepted>,
    reject: Vec<Rejected>,
}

#[derive(FromValue)]
struct Accepted {
    text: String,
    ast: Expression,
}

#[derive(FromValue)]
struct Rejected {
    text: String,
}

fn signed(tree: Expression) -> Expression {
    let boxed = |tree: Box<Expression>| Box::new(signed(*tree));
    let list = |trees: Vec<Expression>| trees.into_iter().map(signed).collect();
    match tree {
        Expression::Unary { operator: UnaryOperator::Negate, operand } => match *operand {
            Expression::Literal(PropertyValue::Number(number)) => Expression::Literal(PropertyValue::Number(-number)),
            operand => Expression::Unary { operator: UnaryOperator::Negate, operand: Box::new(signed(operand)) },
        },
        Expression::Unary { operator, operand } => Expression::Unary { operator, operand: boxed(operand) },
        Expression::Binary { operator, left, right } => Expression::Binary { operator, left: boxed(left), right: boxed(right) },
        Expression::In { value, options } => Expression::In { value: boxed(value), options: list(options) },
        Expression::Call { function, arguments } => Expression::Call { function, arguments: list(arguments) },
        leaf => leaf,
    }
}

#[test]
fn conformance_syntax_holds() {
    let mut reader = serde_json::Deserializer::from_str(include_str!("../🧫️vectors/syntax.json"));
    reader.disable_recursion_limit();
    let json = reader.into_iter::<Json>().next().unwrap().unwrap();
    let suite = <Syntax as semio_framework_value::FromValue>::from_value(json.into()).unwrap();
    assert!(!suite.accept.is_empty() && !suite.reject.is_empty());
    for Accepted { text, ast } in suite.accept {
        let parsed = parse(&text).unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(parsed, signed(ast), "{text}");
    }
    for Rejected { text } in suite.reject {
        assert!(parse(&text).is_err(), "{text}");
    }
}

/// 🎲️ A seeded xorshift generator.
struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    fn word(&mut self) -> String {
        const PARTS: [&str; 16] = ["a", "Z", "_", "7", " ", ".", "`", "'", "\"", "\\", "\n", "é", "😀", "and", "Not", "\u{0}"];
        (0..1 + self.below(4)).map(|_| *self.pick(&PARTS)).collect()
    }

    fn expression(&mut self, depth: usize) -> Expression {
        const BINARY: [Binary; 13] = [Binary::Add, Binary::Subtract, Binary::Multiply, Binary::Divide, Binary::Modulo, Binary::Equal, Binary::NotEqual, Binary::Less, Binary::LessEqual, Binary::Greater, Binary::GreaterEqual, Binary::And, Binary::Or];
        const ONE: [Function; 8] = [Function::Abs, Function::Floor, Function::Ceil, Function::Round, Function::Sin, Function::Cos, Function::Length, Function::Coalesce];
        const TWO: [Function; 6] = [Function::Contains, Function::StartsWith, Function::EndsWith, Function::Min, Function::Max, Function::Coalesce];
        const NUMBERS: [f64; 10] = [0.0, 1.0, -1.0, 2.5, -0.000001, 1.5e-7, 1e21, -1e300, 9007199254740993.0, 0.1];
        let kind = if depth == 0 { self.below(5) } else { self.below(12) };
        match kind {
            0 => Expression::Literal(match self.below(4) {
                0 => PropertyValue::Null,
                1 => PropertyValue::Bool(self.below(2) == 0),
                2 => PropertyValue::Number(*self.pick(&NUMBERS)),
                _ => PropertyValue::String(self.word()),
            }),
            1 => Expression::Parameter(self.word()),
            2 => Expression::Property { var: self.word(), property: self.word() },
            3 => Expression::PortProperty { var: self.word(), port: self.word(), property: self.word() },
            4 => Expression::Degree { var: self.word() },
            5 => Expression::Unary { operator: *self.pick(&[UnaryOperator::Not, UnaryOperator::Negate]), operand: Box::new(self.expression(depth - 1)) },
            6..=8 => Expression::Binary { operator: *self.pick(&BINARY), left: Box::new(self.expression(depth - 1)), right: Box::new(self.expression(depth - 1)) },
            9 => Expression::In { value: Box::new(self.expression(depth - 1)), options: (0..self.below(3)).map(|_| self.expression(depth - 1)).collect() },
            10 => Expression::Call { function: *self.pick(&ONE), arguments: vec![self.expression(depth - 1)] },
            _ => Expression::Call { function: *self.pick(&TWO), arguments: vec![self.expression(depth - 1), self.expression(depth - 1)] },
        }
    }
}

#[test]
fn printed_random_expressions_parse_back() {
    let mut random = Random(0x5eed_0001);
    let mut checked = 0;
    for _ in 0..20_000 {
        let depth = 1 + random.below(5);
        let expression = random.expression(depth);
        let printed = print(&expression).unwrap();
        match parse(&printed) {
            Err(SyntaxError { code: Code::TooLong | Code::TooManyTokens, .. }) => continue,
            parsed => assert_eq!(parsed, Ok(expression), "{printed}"),
        }
        checked += 1;
    }
    assert!(checked > 19_000, "{checked}");
}

fn exercise(random: &mut Random, source: &str) {
    let scope = Scope { variables: vec![Variable { name: "a".into(), properties: vec!["x".into()], ports: vec![Port { name: "p".into(), properties: vec!["q".into()] }], ..Default::default() }], parameters: vec![Parameter { name: "n".into(), kind: None }] };
    let mut end = 0;
    for span in tokens(source) {
        assert!(span.start >= end && span.end > span.start && source.is_char_boundary(span.start) && source.is_char_boundary(span.end), "{source:?} {span:?}");
        end = span.end;
    }
    let offset = random.below(source.len() + 2);
    for suggestion in suggest(source, offset, &scope) {
        assert!(suggestion.start <= suggestion.end && source.get(suggestion.start..suggestion.end).is_some(), "{source:?} {offset}");
    }
    if let Err(error) = parse(source) {
        assert!(error.start <= error.end && error.end <= source.len(), "{source:?} {error:?}");
    }
    if let Ok(renamed) = rename(source, "a", "b c") {
        assert!(parse(&renamed).is_ok() || renamed.len() > MAXIMUM_BYTES, "{source:?} {renamed:?}");
    }
}

#[test]
fn random_bytes_and_token_soup_never_panic() {
    const SOUP: [&str; 40] = ["a", "p", "x", ".", "(", ")", "[", "]", ",", " ", "1", "2.5", "e", "-", "+", "*", "/", "%", "=", "!=", "<=", ">", "!", "and", "or", "not", "in", "degree", "abs", "min", "'", "\"", "`", "\\", "$", "n", "é", "😀", "\n", "#"];
    let mut random = Random(0x5eed_0002);
    for _ in 0..20_000 {
        let bytes: Vec<u8> = (0..random.below(48)).map(|_| random.below(256) as u8).collect();
        exercise(&mut random, &String::from_utf8_lossy(&bytes));
        let soup: String = (0..random.below(32)).map(|_| *random.pick(&SOUP)).collect();
        exercise(&mut random, &soup);
    }
    for part in SOUP {
        exercise(&mut random, &part.repeat(5000));
    }
}
