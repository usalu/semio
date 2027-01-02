//! 🧪️ Language-neutral vectors and the engine's behavioural laws.
use std::task::Poll;

use semio_framework_value::ToValue;
use semio_framework_value_derive::FromValue;
use semio_s_trinity_port_graph_rewriting::*;

const FILES: [(&str, &str); 6] = [
    ("matching", include_str!("../🧫️vectors/matching.json")),
    ("rewriting", include_str!("../🧫️vectors/rewriting.json")),
    ("termination", include_str!("../🧫️vectors/termination.json")),
    ("diagnostics", include_str!("../🧫️vectors/diagnostics.json")),
    ("random", include_str!("../🧫️vectors/random.json")),
    ("second-wave", include_str!("../🧫️vectors/second-wave.json")),
];

#[derive(FromValue)]
struct Vectors {
    vectors: Vec<Vector>,
}

#[derive(FromValue)]
struct Vector {
    name: String,
    rule: Rule,
    graph: PortGraph,
    #[value(default)]
    bindings: Properties,
    #[value(default)]
    selected: Option<Match>,
    #[value(default)]
    domain: Option<Domain>,
    expected: Expected,
}

#[derive(FromValue)]
struct Expected {
    #[value(default)]
    matches: Vec<Match>,
    #[value(default)]
    outcome: Option<Ending>,
    #[value(default)]
    steps: usize,
    #[value(default)]
    graph: Option<PortGraph>,
    #[value(default)]
    diagnostics: Option<Vec<Diagnostic>>,
    #[value(default)]
    warnings: Vec<Diagnostic>,
    #[value(default)]
    miss: Option<String>,
}

#[derive(Debug, PartialEq, FromValue)]
struct Ending {
    kind: String,
    #[value(default)]
    start: Option<u32>,
    #[value(default)]
    period: Option<u32>,
    #[value(default)]
    code: Option<String>,
}

impl Ending {
    fn of(outcome: &Outcome) -> Self {
        let (kind, start, period, code) = match outcome {
            Outcome::Converged => ("converged", None, None, None),
            Outcome::Completed => ("completed", None, None, None),
            Outcome::StepLimit => ("step-limit", None, None, None),
            Outcome::SizeLimit => ("size-limit", None, None, None),
            Outcome::MatchLimit => ("match-limit", None, None, None),
            Outcome::Cycle { start, period } => ("cycle", Some(*start), Some(*period), None),
            Outcome::Cancelled => ("cancelled", None, None, None),
            Outcome::Refused(problem) => ("refused", None, None, problem.code.to_value().as_str().map(str::to_string)),
        };
        Self { kind: kind.to_string(), start, period, code }
    }
}

fn vectors() -> Vec<Vector> {
    FILES
        .iter()
        .flat_map(|(file, text)| {
            let parsed: Vectors = from_json_str(text, JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{file}: {error:?}"));
            parsed.vectors
        })
        .collect()
}

fn run(rewrite: &mut Rewrite, budget: u32) -> Outcome {
    for _ in 0..5_000_000 {
        if let Progress::Done(outcome) = rewrite.advance(budget) {
            return outcome;
        }
    }
    panic!("the run did not end");
}

fn start(vector: &Vector) -> Rewrite {
    let rewrite = Rewrite::new(vector.graph.clone(), vector.rule.clone(), vector.bindings.clone(), vector.selected.clone()).unwrap_or_else(|problems| panic!("{}: {problems:?}", vector.name));
    match &vector.domain {
        Some(domain) => rewrite.with_domain(domain.clone()),
        None => rewrite,
    }
}

fn searcher(vector: &Vector) -> MatchSearch {
    let search = MatchSearch::new(&vector.rule, &vector.bindings).unwrap();
    match &vector.domain {
        Some(domain) => search.with_domain(domain.clone()),
        None => search,
    }
}

fn search(vector: &Vector, graph: &PortGraph, budget: u32) -> (Vec<Match>, SearchEnd) {
    let mut search = searcher(vector);
    loop {
        if let Poll::Ready(end) = search.advance(graph, budget) {
            return (search.matches().to_vec(), end);
        }
    }
}

fn replay(initial: &PortGraph, steps: &[Step]) -> PortGraph {
    let mut graph = initial.clone();
    for effect in steps.iter().flat_map(|step| &step.effects) {
        graph.apply(effect).unwrap();
    }
    graph
}

fn sorted(mut problems: Vec<Diagnostic>) -> Vec<String> {
    problems.sort_by_key(|problem| format!("{problem:?}"));
    problems.into_iter().map(|problem| format!("{problem:?}")).collect()
}

#[test]
fn vectors_give_the_expected_matches_outcomes_and_graphs() {
    let mut failures = Vec::new();
    for vector in vectors() {
        if let Some(expected) = &vector.expected.diagnostics {
            if sorted(diagnose(&vector.rule)) != sorted(expected.clone()) {
                failures.push(format!("{}: diagnostics {:?}", vector.name, diagnose(&vector.rule)));
            }
            continue;
        }
        let (matches, end) = search(&vector, &vector.graph, 1_000_000);
        let limit = vector.rule.strategy.limits.matches as usize;
        let agrees = if vector.expected.matches.len() > limit {
            end == SearchEnd::Truncated && matches.len() == limit && matches.iter().all(|found| vector.expected.matches.contains(found))
        } else {
            end == SearchEnd::Complete && matches == vector.expected.matches
        };
        if !agrees {
            failures.push(format!("{}: matches {matches:?}", vector.name));
        }
        let mut rewrite = start(&vector);
        let outcome = Ending::of(&run(&mut rewrite, 1_000_000));
        if Some(&outcome) != vector.expected.outcome.as_ref() || rewrite.steps().len() != vector.expected.steps {
            failures.push(format!("{}: {outcome:?} after {} steps", vector.name, rewrite.steps().len()));
        }
        if Some(rewrite.graph()) != vector.expected.graph.as_ref() {
            failures.push(format!("{}: graph {}", vector.name, to_json_string(rewrite.graph())));
        }
        let unknown: Vec<_> = rewrite.warnings().iter().filter(|warning| warning.code == DiagnosticCode::UnknownProperty).cloned().collect();
        if sorted(unknown) != sorted(vector.expected.warnings.clone()) {
            failures.push(format!("{}: warnings {:?}", vector.name, rewrite.warnings()));
        }
        if let Some(miss) = &vector.expected.miss {
            let mut explaining = searcher(&vector);
            while explaining.advance(&vector.graph, 64).is_pending() {}
            let found = explaining.explanation().map(|explanation| reason(&explanation.reason).0);
            if found != Some(miss.as_str()) {
                failures.push(format!("{}: miss {found:?}", vector.name));
            }
        }
    }
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

fn runnable() -> impl Iterator<Item = Vector> {
    vectors().into_iter().filter(|vector| vector.expected.diagnostics.is_none())
}

#[test]
fn a_budget_of_one_gives_the_same_result_as_a_large_budget() {
    for vector in runnable() {
        let (mut small, mut large) = (start(&vector), start(&vector));
        assert_eq!(run(&mut small, 1), run(&mut large, u32::MAX), "{}", vector.name);
        assert_eq!(small.steps(), large.steps(), "{}", vector.name);
        assert_eq!(small.graph(), large.graph(), "{}", vector.name);
        assert_eq!(search(&vector, &vector.graph, 1), search(&vector, &vector.graph, u32::MAX), "{}", vector.name);
    }
}

#[test]
fn effects_replay_to_the_committed_graph() {
    for vector in runnable() {
        let mut rewrite = start(&vector);
        run(&mut rewrite, 7);
        let replayed = replay(&vector.graph, rewrite.steps());
        assert_eq!(&replayed, rewrite.graph(), "{}", vector.name);
        assert_eq!(search(&vector, &replayed, 64), search(&vector, rewrite.graph(), 64), "{}", vector.name);
    }
}

#[test]
fn cancelling_anywhere_keeps_the_last_committed_graph() {
    for vector in runnable().step_by(3) {
        for cut in [0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610] {
            let mut rewrite = start(&vector);
            let mut done = false;
            for _ in 0..cut {
                done = matches!(rewrite.advance(1), Progress::Done(_));
            }
            rewrite.cancel();
            let Progress::Done(outcome) = rewrite.advance(u32::MAX) else { panic!("{}: still running", vector.name) };
            assert!(done || matches!(outcome, Outcome::Cancelled | Outcome::Refused(_) | Outcome::Completed), "{}: {outcome:?}", vector.name);
            assert_eq!(&replay(&vector.graph, rewrite.steps()), rewrite.graph(), "{} cut {cut}", vector.name);
        }
    }
}

fn parse<T: semio_framework_value::FromValue>(text: &str) -> T {
    from_json_str(text, JsonMemberPolicy::Reject).unwrap()
}

#[test]
fn an_exhausted_isomorphism_bound_continues_to_the_step_limit() {
    let rule: Rule = parse(r#"{"left":{"nodes":[{"var":"a","kind":"A"}]},"right":{"nodes":[{"var":"b","kind":"A"}]},"strategy":{"mode":"exhaustive","limits":{"steps":5}}}"#);
    let graph: PortGraph = parse(r#"{"nodes":[{"id":"n","kind":"A"}]}"#);
    let mut bounded = Rewrite::new(graph.clone(), rule.clone(), Properties::new(), None).unwrap();
    bounded.set_isomorphism_bound(0);
    assert_eq!(run(&mut bounded, 3), Outcome::StepLimit);
    assert_eq!(bounded.steps().len(), 5);
    let mut confirmed = Rewrite::new(graph, rule, Properties::new(), None).unwrap();
    assert_eq!(run(&mut confirmed, 3), Outcome::Cycle { start: 0, period: 1 });
}

#[test]
fn non_finite_numbers_are_refused_everywhere() {
    let node = Node { id: "n".into(), x: f64::NAN, ..Node::default() };
    assert_eq!(PortGraph::from_parts(vec![node], Vec::new()).unwrap_err()[0].code, DiagnosticCode::NonFiniteNumber);
    let mut rule: Rule = parse(r#"{"left":{"nodes":[{"var":"a"}]},"right":{"nodes":[{"var":"a"}]}}"#);
    rule.assignments.push(Assignment { var: "a".into(), property: "w".into(), value: Expression::Literal(Value::Number(f64::INFINITY)) });
    assert_eq!(diagnose(&rule)[0].code, DiagnosticCode::NonFiniteNumber);
    rule.assignments[0].value = Expression::Parameter("p".into());
    let bindings = Properties::from([("p".to_string(), Value::Number(f64::NAN))]);
    assert_eq!(MatchSearch::new(&rule, &bindings).err().unwrap()[0].code, DiagnosticCode::NonFiniteNumber);
    assert_eq!(MatchSearch::new(&rule, &Properties::new()).err().unwrap()[0].code, DiagnosticCode::UnboundParameter);
}

#[test]
fn rules_and_graphs_round_trip_through_json() {
    for vector in vectors() {
        assert_eq!(parse::<Rule>(&to_json_string(&vector.rule)), vector.rule, "{}", vector.name);
        assert_eq!(parse::<PortGraph>(&to_json_string(&vector.graph)), vector.graph, "{}", vector.name);
    }
}

#[test]
fn no_work_happens_without_a_budget() {
    for vector in runnable().take(5) {
        let mut rewrite = start(&vector);
        assert!(matches!(rewrite.advance(0), Progress::Running { steps: 0, .. }));
        let mut search = MatchSearch::new(&vector.rule, &vector.bindings).unwrap();
        assert!(search.advance(&vector.graph, 0).is_pending());
        assert!(search.matches().is_empty());
    }
}

#[derive(FromValue)]
struct Conformance {
    cases: Vec<Case>,
}

#[derive(FromValue)]
struct Case {
    name: String,
    graph: PortGraph,
    rule: Rule,
    #[value(default)]
    bindings: Properties,
    #[value(default)]
    selected: Option<Match>,
    #[value(default, rename = "cancelBeforeAdvance")]
    cancel_before_advance: bool,
    expect: Expect,
}

#[derive(FromValue)]
struct Expect {
    #[value(default)]
    diagnostics: Vec<Diagnostic>,
    #[value(default)]
    truncated: bool,
    #[value(default)]
    matches: Vec<Match>,
    #[value(default)]
    explanation: Option<Miss>,
    #[value(default)]
    result: Option<Finish>,
}

#[derive(FromValue)]
struct Miss {
    reason: String,
    #[value(rename = "elementOneOf")]
    element_one_of: Vec<String>,
    #[value(rename = "maxPartialSize")]
    max_partial_size: usize,
    #[value(default)]
    group: Option<String>,
}

#[derive(FromValue)]
struct Finish {
    outcome: Ending,
    steps: usize,
    #[value(rename = "stepMatches")]
    step_matches: Vec<Vec<Match>>,
    warnings: Vec<Diagnostic>,
    graph: PortGraph,
}

fn reason(miss: &MissReason) -> (&'static str, Option<String>) {
    match miss {
        MissReason::NoCandidate => ("noCandidate", None),
        MissReason::KindMissing => ("kindMissing", None),
        MissReason::PortMissing => ("portMissing", None),
        MissReason::NotConnected => ("notConnected", None),
        MissReason::NotInjective => ("notInjective", None),
        MissReason::ConditionFalse => ("conditionFalse", None),
        MissReason::Forbidden { group } => ("forbidden", Some(group.clone())),
        MissReason::Dangling => ("dangling", None),
        MissReason::Inadmissible => ("inadmissible", None),
    }
}

fn searched(case: &Case, budget: u32) -> Vec<String> {
    let mut problems = Vec::new();
    let mut search = MatchSearch::new(&case.rule, &case.bindings).unwrap();
    let end = loop {
        if let Poll::Ready(end) = search.advance(&case.graph, budget) {
            break end;
        }
    };
    if search.matches() != case.expect.matches || (end == SearchEnd::Truncated) != case.expect.truncated {
        problems.push(format!("{end:?} with {} matches instead of {}", search.matches().len(), case.expect.matches.len()));
    }
    if let Some(expected) = &case.expect.explanation {
        let found = search.explanation();
        let agrees = found.as_ref().is_some_and(|found| {
            let element = found.element.as_ref().map_or(expected.element_one_of.is_empty(), |element| expected.element_one_of.contains(element));
            element && reason(&found.reason) == (expected.reason.as_str(), expected.group.clone()) && found.partial.nodes.len() + found.partial.edges.len() <= expected.max_partial_size
        });
        if !agrees {
            problems.push(format!("explanation {found:?} instead of {} at {:?}", expected.reason, expected.element_one_of));
        }
    }
    problems
}

fn finished(case: &Case, expected: &Finish, budget: u32) -> Vec<String> {
    let mut problems = Vec::new();
    let mut rewrite = Rewrite::new(case.graph.clone(), case.rule.clone(), case.bindings.clone(), case.selected.clone()).unwrap();
    if case.cancel_before_advance {
        rewrite.cancel();
    }
    let outcome = Ending::of(&run(&mut rewrite, budget));
    if outcome != expected.outcome || rewrite.steps().len() != expected.steps {
        problems.push(format!("{outcome:?} after {} steps instead of {:?} after {}", rewrite.steps().len(), expected.outcome, expected.steps));
    }
    if !rewrite.steps().iter().map(|step| &step.matches).eq(&expected.step_matches) {
        problems.push("other matches per step".to_string());
    }
    if sorted(rewrite.warnings().to_vec()) != sorted(expected.warnings.clone()) {
        problems.push(format!("warnings {:?} instead of {:?}", rewrite.warnings(), expected.warnings));
    }
    if rewrite.graph() != &expected.graph {
        problems.push(format!("graph {} instead of {}", to_json_string(rewrite.graph()), to_json_string(&expected.graph)));
    }
    problems
}

fn conforms(case: &Case) -> Vec<String> {
    let refused = case.expect.diagnostics.iter().any(|problem| problem.severity == Severity::Error);
    if refused {
        let found = Rewrite::new(case.graph.clone(), case.rule.clone(), case.bindings.clone(), None).err().unwrap_or_default();
        let missing = case.expect.diagnostics.iter().filter(|problem| !found.contains(problem));
        return missing.map(|problem| format!("{problem:?} not in {found:?}")).collect();
    }
    let found = diagnose(&case.rule);
    let missing = case.expect.diagnostics.iter().filter(|problem| !found.contains(problem)).map(|problem| format!("{problem:?} not in {found:?}"));
    let runs = [1, u32::MAX].into_iter().flat_map(|budget| searched(case, budget).into_iter().chain(case.expect.result.iter().flat_map(move |expected| finished(case, expected, budget))));
    missing.chain(runs).collect()
}

#[test]
fn the_conformance_suite_holds_for_small_and_large_budgets() {
    let suite: Conformance = parse(include_str!("../🧫️vectors/conformance.json"));
    assert!(suite.cases.len() >= 200);
    let failures: Vec<String> = suite.cases.iter().flat_map(|case| conforms(case).into_iter().map(|problem| format!("{}: {}", case.name, problem.chars().take(600).collect::<String>()))).collect();
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

#[path = "retirement-leaves.rs"]
mod retirement_leaves;

#[path = "port-bindings.rs"]
mod port_bindings;

#[path = "node-bindings.rs"]
mod node_bindings;

#[path = "shared-step.rs"]
mod shared_step;
