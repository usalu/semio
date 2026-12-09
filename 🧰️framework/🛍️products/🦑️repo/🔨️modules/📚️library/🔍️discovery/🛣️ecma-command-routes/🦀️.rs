//! 🛣️ Command-router recognition for package `📜️script.ts` shims: only value-bound, lexically scoped command routing is accepted. A faithful port of `ecmaCommandRouterModule`.
//! Only the grammar's `maxDelegationStatements` is read by the TypeScript, so that is the single grammar input. The four literal patterns of the TypeScript are hand-coded.
//! @see 🛣️ecma-command-routes/🟦️.ts
//! @see ../../../../../../../🔨️modules/📚️compiler/📖️syntax/🟨️ecma/🌳️program/🦀️.rs

use semio_framework_ecma_syntax::program::{program, Body, Expr, Pattern, Prop, Statement};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

const OWNED_PROGRAM: &str = "runScriptProgram";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Pending, ImportValue, ImportType, Class, Parameter, Data, Finite, Receipt, Closure, Router }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Value { Invalid, Data, Finite, Receipt, Module, Closure, Router, Error, Console, Process }

#[derive(Clone)]
struct Binding { kind: Kind, imported: Option<String>, module: Option<String> }

fn binding(kind: Kind) -> Binding { Binding { kind, imported: None, module: None } }

struct Node { bindings: RefCell<HashMap<String, Binding>>, parent: Option<Scope> }

#[derive(Clone)]
struct Scope(Rc<Node>);

impl Scope {
    fn new(parent: Option<&Scope>) -> Self { Scope(Rc::new(Node { bindings: RefCell::new(HashMap::new()), parent: parent.cloned() })) }

    fn define(&self, name: &str, row: Binding) -> bool {
        let mut rows = self.0.bindings.borrow_mut();
        if rows.contains_key(name) { return false; }
        rows.insert(name.to_owned(), row);
        true
    }

    fn initialize(&self, name: &str, row: Binding) -> bool {
        let mut rows = self.0.bindings.borrow_mut();
        if rows.get(name).map(|current| current.kind) != Some(Kind::Pending) { return false; }
        rows.insert(name.to_owned(), row);
        true
    }

    fn resolve(&self, name: &str) -> Option<Binding> { self.0.bindings.borrow().get(name).cloned().or_else(|| self.0.parent.as_ref().and_then(|parent| parent.resolve(name))) }
}

#[derive(Default)]
struct Validation { terminals: usize, classes: HashSet<String>, wired: HashSet<String> }

fn req(value: &Option<Box<Expr>>) -> &Expr { value.as_deref().expect("parser node field") }

fn args(value: &Expr) -> &[Expr] { value.arguments.as_deref().unwrap_or_default() }

fn text_property(value: &Expr) -> Option<&str> { match &value.property { Some(Prop::Name(name)) => Some(name), _ => None } }

fn is_name(value: &Expr, property: &str) -> bool { text_property(value) == Some(property) }

fn unwrap(expression: &Expr) -> &Expr {
    let mut value = expression;
    while matches!(value.kind.as_str(), "unary" | "parenthesized" | "nonnull") && (value.kind != "unary" || value.operator.as_deref() == Some("await")) { value = req(&value.object); }
    value
}

fn identifier(expression: &Expr) -> Option<&str> { let value = unwrap(expression); (value.kind == "identifier").then(|| value.name.as_deref().unwrap_or_default()) }

fn intrinsic(scope: &Scope, name: &str) -> Value {
    if scope.resolve(name).is_some() { return Value::Invalid; }
    match name { "console" => Value::Console, "process" => Value::Process, "Error" => Value::Error, _ => Value::Invalid }
}

fn imported_root(expression: &Expr, scope: &Scope) -> Option<Binding> {
    let mut value = unwrap(expression);
    while value.kind == "member" { value = unwrap(req(&value.object)); }
    identifier(value).and_then(|name| scope.resolve(name)).filter(|row| row.kind == Kind::ImportValue)
}

fn argument(expression: &Expr, scope: &Scope) -> bool { matches!(value_of(expression, scope), Value::Data | Value::Finite | Value::Receipt | Value::Closure | Value::Router) }

fn parameter_scope(parent: &Scope, patterns: &[Pattern]) -> Option<Scope> {
    let nested = Scope::new(Some(parent));
    for pattern in patterns { for name in &pattern.names { if !nested.define(name, binding(Kind::Parameter)) { return None; } } }
    Some(nested)
}

fn closure(expression: &Expr, scope: &Scope) -> bool {
    let parameters = expression.parameters.as_deref().unwrap_or_default();
    if expression.kind != "arrow" || parameters.iter().any(|pattern| pattern.defaults || pattern.destructured) { return false; }
    let Some(nested) = parameter_scope(scope, parameters) else { return false };
    match &expression.body {
        Some(Body::Block(rows)) => route_block(rows, &nested, &mut Validation::default(), true, true, 64),
        Some(Body::Expr(body)) => value_of(body, &nested) == Value::Receipt,
        None => value_of(&Expr::default(), &nested) == Value::Receipt,
    }
}

fn single_parameter_arrow<'a>(arguments: &'a [Expr], scope: &Scope) -> Option<(&'a Expr, Scope)> {
    let arrow = arguments.first().filter(|row| arguments.len() == 1 && row.kind == "arrow")?;
    let parameters = arrow.parameters.as_deref().unwrap_or_default();
    let pattern = parameters.first().filter(|pattern| parameters.len() == 1 && !pattern.defaults && !pattern.destructured)?;
    let nested = Scope::new(Some(scope));
    nested.define(&pattern.names[0], binding(Kind::Parameter));
    Some((arrow, nested))
}

fn collection_call(expression: &Expr, scope: &Scope) -> Value {
    let callee = unwrap(req(&expression.callee));
    let (receiver, member) = (req(&callee.object), text_property(callee).unwrap_or_default());
    let receiver_value = value_of(receiver, scope);
    let arguments = args(expression);
    let data_like = matches!(receiver_value, Value::Data | Value::Finite | Value::Receipt);
    if member == "at" || member == "includes" { return if arguments.iter().all(|row| argument(row, scope)) && data_like { Value::Data } else { Value::Invalid }; }
    if member == "test" { return if unwrap(receiver).kind == "regex" && arguments.len() == 1 && argument(&arguments[0], scope) { Value::Data } else { Value::Invalid }; }
    if member == "some" {
        if !data_like { return Value::Invalid; }
        let Some((arrow, nested)) = single_parameter_arrow(arguments, scope) else { return Value::Invalid };
        let Some(Body::Expr(body)) = &arrow.body else { return Value::Invalid };
        return if value_of(body, &nested) == Value::Data { Value::Data } else { Value::Invalid };
    }
    if member != "map" && member != "flatMap" || receiver_value != Value::Finite { return Value::Invalid; }
    let Some((arrow, nested)) = single_parameter_arrow(arguments, scope) else { return Value::Invalid };
    match &arrow.body {
        Some(Body::Block(rows)) => if !route_block(rows, &nested, &mut Validation::default(), false, true, 64) { return Value::Invalid; },
        Some(Body::Expr(body)) => if !argument(body, &nested) { return Value::Invalid; },
        None => return Value::Invalid,
    }
    Value::Finite
}

const COMPARISONS: [&str; 11] = ["??", "||", "&&", "===", "!==", "==", "!=", "<", "<=", ">", ">="];

fn registration_value(expression: &Expr, scope: &Scope) -> bool {
    let value = unwrap(expression);
    match value.kind.as_str() {
        "literal" | "regex" => true,
        "identifier" => {
            let name = value.name.as_deref().unwrap_or_default();
            if name == "this" || name == "undefined" { return true; }
            matches!(scope.resolve(name).map(|row| row.kind), Some(Kind::Class | Kind::Data | Kind::Finite | Kind::ImportValue))
        }
        "member" => (matches!(value.property, Some(Prop::Name(_))) || matches!(&value.property, Some(Prop::Expr(inner)) if registration_value(inner, scope))) && value_of(value, scope) == Value::Data,
        "template" => value.expressions.as_deref().unwrap_or_default().iter().all(|row| registration_value(row, scope)),
        "array" => value.elements.as_deref().unwrap_or_default().iter().all(|row| registration_value(if row.kind == "spread" { req(&row.object) } else { row }, scope)),
        "object" => value.properties.as_deref().unwrap_or_default().iter().all(|row| (row.computed != Some(true) || row.key.as_ref().is_some_and(|key| registration_value(key, scope))) && registration_value(if row.value.kind == "spread" { req(&row.value.object) } else { &row.value }, scope)),
        "binary" => COMPARISONS.contains(&value.operator.as_deref().unwrap_or_default()) && registration_value(req(&value.left), scope) && registration_value(req(&value.right), scope),
        "conditional" => registration_value(req(&value.condition), scope) && registration_value(req(&value.when_true), scope) && registration_value(req(&value.when_false), scope),
        "call" => {
            let row = imported_root(req(&value.callee), scope);
            matches!(row.and_then(|row| row.imported).as_deref(), Some("dirname" | "fileURLToPath")) && args(value).len() == 1 && registration_value(&args(value)[0], scope)
        }
        _ => false,
    }
}

fn literal_segments_admit(path: &str) -> bool { path.split('/').any(|segment| segment == "🧪️tests" || segment == "🧪️") }

fn inner_literal(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= 2 { String::new() } else { chars[1..chars.len() - 1].iter().collect() }
}

fn value_of(expression: &Expr, scope: &Scope) -> Value {
    if expression.kind == "unary" {
        if expression.operator.as_deref() == Some("await") { return value_of(req(&expression.object), scope); }
        return if expression.operator.as_deref() == Some("!") && argument(req(&expression.object), scope) { Value::Data } else { Value::Invalid };
    }
    let value = unwrap(expression);
    match value.kind.as_str() {
        "literal" | "regex" => return Value::Data,
        "identifier" => {
            let name = value.name.as_deref().unwrap_or_default();
            if name == "this" || name == "undefined" { return Value::Data; }
            let Some(row) = scope.resolve(name) else { return intrinsic(scope, name) };
            return match row.kind {
                Kind::Pending | Kind::ImportType => Value::Invalid,
                Kind::ImportValue | Kind::Class | Kind::Parameter | Kind::Data => Value::Data,
                Kind::Finite => Value::Finite, Kind::Receipt => Value::Receipt, Kind::Closure => Value::Closure, Kind::Router => Value::Router,
            };
        }
        "template" => return if value.expressions.as_deref().unwrap_or_default().iter().all(|row| argument(row, scope)) { Value::Data } else { Value::Invalid },
        "array" => return if value.elements.as_deref().unwrap_or_default().iter().all(|row| argument(if row.kind == "spread" { req(&row.object) } else { row }, scope)) { Value::Finite } else { Value::Invalid },
        "object" => return if value.properties.as_deref().unwrap_or_default().iter().all(|row| (row.computed != Some(true) || row.key.as_ref().is_some_and(|key| argument(key, scope))) && argument(if row.value.kind == "spread" { req(&row.value.object) } else { &row.value }, scope)) { Value::Data } else { Value::Invalid },
        "conditional" => return if argument(req(&value.condition), scope) && argument(req(&value.when_true), scope) && argument(req(&value.when_false), scope) { Value::Data } else { Value::Invalid },
        "binary" => return if COMPARISONS.contains(&value.operator.as_deref().unwrap_or_default()) && argument(req(&value.left), scope) && argument(req(&value.right), scope) { Value::Data } else { Value::Invalid },
        "arrow" => return if closure(value, scope) { Value::Closure } else { Value::Invalid },
        "member" => {
            if identifier(req(&value.object)) == Some("import") && is_name(value, "meta") && scope.resolve("import").is_none() { return Value::Data; }
            let base = value_of(req(&value.object), scope);
            if matches!(base, Value::Invalid | Value::Module | Value::Closure | Value::Error) { return Value::Invalid; }
            if let Some(Prop::Expr(property)) = &value.property { if !argument(property, scope) { return Value::Invalid; } }
            return if base == Value::Finite { Value::Finite } else { Value::Data };
        }
        "new" => return new_value(value, scope),
        "call" => {}
        _ => return Value::Invalid,
    }
    call_value(value, scope)
}

fn new_value(value: &Expr, scope: &Scope) -> Value {
    let name = identifier(req(&value.callee));
    let row = name.and_then(|name| scope.resolve(name));
    if name == Some("Error") && row.is_none() && args(value).iter().all(|item| status(item, scope)) { return Value::Error; }
    let Some(row) = row.filter(|row| row.kind == Kind::ImportValue && args(value).iter().all(|item| argument(item, scope))) else { return Value::Invalid };
    if row.imported.as_deref() == Some("ScriptRouter") { return if args(value).iter().all(|item| registration_value(item, scope)) { Value::Router } else { Value::Invalid }; }
    Value::Receipt
}

fn call_value(value: &Expr, scope: &Scope) -> Value {
    let callee = unwrap(req(&value.callee));
    let all_arguments = || args(value).iter().all(|item| argument(item, scope));
    if callee.kind == "identifier" && callee.name.as_deref() == Some("import") && scope.resolve("import").is_none() {
        let first = args(value).first();
        return if args(value).len() == 1 && first.is_some_and(|row| row.kind == "literal" && literal_segments_admit(&inner_literal(row.value.as_deref().unwrap_or_default()))) { Value::Module } else { Value::Invalid };
    }
    if callee.kind == "identifier" {
        let row = scope.resolve(callee.name.as_deref().unwrap_or_default());
        return match row.map(|row| row.kind) {
            Some(Kind::Closure | Kind::ImportValue) if all_arguments() => Value::Receipt,
            _ => Value::Invalid,
        };
    }
    if callee.kind != "member" { return Value::Invalid; }
    let member = text_property(callee).unwrap_or_default();
    if member.is_empty() { return Value::Invalid; }
    let receiver = value_of(req(&callee.object), scope);
    if receiver == Value::Console && (member == "log" || member == "error") { return if args(value).iter().all(|item| status(item, scope)) { Value::Receipt } else { Value::Invalid }; }
    if receiver == Value::Process && member == "exit" { return if args(value).len() == 1 && argument(&args(value)[0], scope) { Value::Receipt } else { Value::Invalid }; }
    if matches!(member, "at" | "includes" | "some" | "map" | "flatMap" | "test") { return collection_call(value, scope); }
    if member == "run" {
        let instance = unwrap(req(&callee.object));
        let constructor = if instance.kind == "new" { identifier(req(&instance.callee)) } else { None };
        let row = constructor.and_then(|name| scope.resolve(name));
        if row.is_some_and(|row| row.kind == Kind::ImportValue) && all_arguments() { return Value::Receipt; }
    }
    if imported_root(callee, scope).is_some() && all_arguments() { Value::Receipt } else { Value::Invalid }
}

fn status(expression: &Expr, scope: &Scope) -> bool {
    let value = unwrap(expression);
    if value.kind == "binary" && value.operator.as_deref() == Some("+") { return status(req(&value.left), scope) && status(req(&value.right), scope); }
    argument(value, scope)
}

fn define(pattern: &Pattern, initializer: &Expr, scope: &Scope) -> bool {
    if pattern.defaults { return false; }
    let value = value_of(initializer, scope);
    match value {
        Value::Invalid | Value::Console | Value::Process | Value::Error => false,
        Value::Module => pattern.destructured && pattern.names.iter().all(|name| scope.initialize(name, Binding { kind: Kind::ImportValue, imported: Some(name.clone()), module: Some("dynamic-test".to_owned()) })),
        Value::Closure => !pattern.destructured && pattern.names.len() == 1 && scope.initialize(&pattern.names[0], binding(Kind::Closure)),
        other => {
            let kind = match other { Value::Finite => Kind::Finite, Value::Receipt => Kind::Receipt, Value::Router => Kind::Router, _ => Kind::Data };
            pattern.names.iter().all(|name| scope.initialize(name, binding(kind)))
        }
    }
}

fn prebind(rows: &[Statement], scope: &Scope) -> bool {
    for row in rows {
        if row.kind == "class" {
            let Some(name) = row.name.as_deref().filter(|name| !name.is_empty()) else { return false };
            if !scope.define(name, binding(Kind::Pending)) { return false; }
            continue;
        }
        if row.kind != "const" && row.kind != "let" { continue; }
        for declaration in row.declarations.as_deref().unwrap_or_default() { for name in &declaration.pattern.names { if !scope.define(name, binding(Kind::Pending)) { return false; } } }
    }
    true
}

fn is_upper_constant(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_uppercase()) && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn environment(statement: &Statement, scope: &Scope) -> bool {
    let Some(assignment) = statement.expression.as_ref().filter(|row| statement.kind == "expression" && row.kind == "assignment" && row.operator.as_deref() == Some("??=")) else { return false };
    let (left, right) = (req(&assignment.left), req(&assignment.right));
    let first = right.value.as_deref().unwrap_or_default().chars().next();
    if right.kind != "literal" || !first.is_some_and(|c| matches!(c, '"' | '\'') || c.is_ascii_digit()) || left.kind != "member" || !text_property(left).is_some_and(is_upper_constant) { return false; }
    let env = unwrap(req(&left.object));
    env.kind == "member" && is_name(env, "env") && intrinsic(scope, identifier(req(&env.object)).unwrap_or_default()) == Value::Process
}

fn environment_guard(expression: &Expr, scope: &Scope) -> bool {
    let value = unwrap(expression);
    if value.kind != "binary" || value.operator.as_deref() != Some("===") || req(&value.right).kind != "literal" { return false; }
    let left = unwrap(req(&value.left));
    if left.kind != "member" || !matches!(&left.property, Some(Prop::Expr(inner)) if inner.kind == "literal") { return false; }
    let argv = unwrap(req(&left.object));
    argv.kind == "member" && is_name(argv, "argv") && intrinsic(scope, identifier(req(&argv.object)).unwrap_or_default()) == Value::Process
}

fn import_meta_member(expression: &Expr, member: &str, scope: &Scope) -> bool {
    let value = unwrap(expression);
    if value.kind != "member" || !is_name(value, member) || value.optional == Some(true) { return false; }
    let meta = unwrap(req(&value.object));
    meta.kind == "member" && is_name(meta, "meta") && meta.optional != Some(true) && identifier(req(&meta.object)) == Some("import") && scope.resolve("import").is_none()
}

fn branch_rows(statement: &Statement) -> Vec<Statement> { if statement.kind == "block" { statement.body.clone().unwrap_or_default() } else { vec![statement.clone()] } }

fn route_block(rows: &[Statement], scope: &Scope, validation: &mut Validation, guarded: bool, closure_scope: bool, maximum: usize) -> bool {
    if rows.is_empty() || rows.len() > maximum || !prebind(rows, scope) { return false; }
    for row in rows {
        match row.kind.as_str() {
            "const" => { for declaration in row.declarations.as_deref().unwrap_or_default() { if !define(&declaration.pattern, &declaration.initializer, scope) { return false; } } }
            "let" | "var" | "class" | "import" => return false,
            "expression" => if !matches!(value_of(row.expression.as_ref().expect("expression"), scope), Value::Receipt | Value::Module) { return false; },
            "throw" => if !guarded || value_of(row.expression.as_ref().expect("expression"), scope) != Value::Error { return false; },
            "return" => if !guarded && !closure_scope || row.expression.as_ref().is_some_and(|value| value_of(value, scope) != Value::Receipt && !argument(value, scope)) { return false; },
            "block" => if !route_block(row.body.as_deref().unwrap_or_default(), &Scope::new(Some(scope)), validation, guarded, closure_scope, maximum) { return false; },
            "if" => {
                if !argument(row.expression.as_ref().expect("expression"), scope) { return false; }
                let mut branch = |statement: &Statement| route_block(&branch_rows(statement), &Scope::new(Some(scope)), validation, true, closure_scope, maximum);
                let then = row.then.as_deref().expect("then");
                if !branch(then) || row.otherwise.as_deref().is_some_and(|other| !branch(other)) { return false; }
            }
            "for" => {
                let initializer = row.initializer.as_ref().expect("initializer");
                if initializer.defaults || initializer.destructured || initializer.names.len() != 1 { return false; }
                if value_of(row.iterable.as_ref().expect("iterable"), scope) != Value::Finite { return false; }
                let nested = Scope::new(Some(scope));
                nested.define(&initializer.names[0], binding(Kind::Parameter));
                if !route_block(&branch_rows(row.statement.as_deref().expect("statement")), &nested, validation, false, closure_scope, maximum) { return false; }
            }
            _ => return false,
        }
    }
    true
}

fn route_router(expression: &Expr, scope: &Scope, validation: &mut Validation) -> bool {
    let value = unwrap(expression);
    if value.kind == "identifier" { return scope.resolve(value.name.as_deref().unwrap_or_default()).is_some_and(|row| row.kind == Kind::Router); }
    if value.kind == "new" {
        let row = identifier(req(&value.callee)).and_then(|name| scope.resolve(name));
        if !row.is_some_and(|row| row.kind == Kind::ImportValue && row.imported.as_deref() == Some("ScriptRouter")) { return false; }
    } else if value.kind == "call" {
        let callee = unwrap(req(&value.callee));
        if callee.kind != "member" || !is_name(callee, "register") || !route_router(req(&callee.object), scope, validation) { return false; }
    } else { return false; }
    args(value).iter().all(|argument_row| inspect(argument_row, scope, validation))
}

fn inspect(argument_row: &Expr, scope: &Scope, validation: &mut Validation) -> bool {
    let item = unwrap(argument_row);
    match item.kind.as_str() {
        "identifier" => {
            let name = item.name.as_deref().unwrap_or_default();
            let row = scope.resolve(name);
            if row.as_ref().is_some_and(|row| row.kind == Kind::Class) { validation.wired.insert(name.to_owned()); }
            matches!(row.map(|row| row.kind), Some(Kind::Class | Kind::Data | Kind::Finite | Kind::ImportValue)) || name == "this" || name == "undefined"
        }
        "array" => item.elements.as_deref().unwrap_or_default().iter().all(|row| row.kind != "spread" && inspect(row, scope, validation)),
        "object" => item.properties.as_deref().unwrap_or_default().iter().all(|row| (row.computed != Some(true) || row.key.as_ref().is_some_and(|key| argument(key, scope))) && inspect(&row.value, scope, validation)),
        _ => registration_value(item, scope),
    }
}

fn received_terminal(call: &Expr, scope: &Scope, validation: &mut Validation, main_guard: bool) -> bool {
    let arguments = args(call);
    let (Some(environment_row), Some(body)) = (arguments.first(), arguments.get(1)) else { return false };
    let (arrow, root) = (unwrap(body), unwrap(environment_row));
    let parameters = arrow.parameters.as_deref().unwrap_or_default();
    let Some(Body::Expr(arrow_body)) = &arrow.body else { return false };
    if arguments.len() != 2 || arrow.kind != "arrow" || parameters.len() != 1 || root.kind != "member" || !is_name(root, "env") || intrinsic(scope, identifier(req(&root.object)).unwrap_or_default()) != Value::Process { return false; }
    let pattern = &parameters[0];
    let nested = Scope::new(Some(scope));
    if pattern.defaults || pattern.destructured || pattern.names.len() != 1 || !nested.define(&pattern.names[0], binding(Kind::Parameter)) { return false; }
    let statement = Statement { kind: "expression".to_owned(), expression: Some((**arrow_body).clone()), ..Statement::default() };
    terminal(&statement, &nested, validation, main_guard, Some(&pattern.names[0]))
}

fn owned_program(call: &Expr, scope: &Scope) -> bool {
    let row = identifier(req(&call.callee)).and_then(|name| scope.resolve(name));
    row.is_some_and(|row| row.kind == Kind::ImportValue && row.imported.as_deref() == Some(OWNED_PROGRAM) && owned_module(row.module.as_deref().unwrap_or_default())) && args(call).is_empty()
}

fn owned_module(module: &str) -> bool {
    let rest = if let Some(rest) = module.strip_prefix("../") { rest } else if let Some(rest) = module.strip_prefix("./") { rest } else { return false };
    let mut parts: Vec<&str> = rest.split('/').collect();
    parts.pop() == Some("🟦️.ts") && parts.iter().all(|part| !part.is_empty())
}

fn terminal(statement: &Statement, scope: &Scope, validation: &mut Validation, main_guard: bool, issued: Option<&str>) -> bool {
    if statement.kind != "expression" { return false; }
    let expression = unwrap(statement.expression.as_ref().expect("expression"));
    if expression.kind != "call" { return false; }
    if main_guard && issued.is_none() && owned_program(expression, scope) { validation.terminals += 1; return true; }
    let callee = unwrap(req(&expression.callee));
    let received = identifier(req(&expression.callee));
    let receiver = received.and_then(|name| scope.resolve(name));
    if receiver.as_ref().is_some_and(|row| row.kind == Kind::ImportValue && row.imported.as_deref() == Some("receiveScriptProcessInvocation")) { return issued.is_none() && received_terminal(expression, scope, validation, main_guard); }
    let router_receiver = callee.kind == "member" && is_name(callee, "run") && (scope.resolve(identifier(req(&callee.object)).unwrap_or_default()).is_some_and(|row| row.kind == Kind::Router) || route_router(req(&callee.object), scope, validation));
    if main_guard && router_receiver {
        let arguments = args(expression);
        let only = arguments.len() == if issued.is_none() { 1 } else { 2 };
        let last = if issued.is_some() { arguments.get(1).map(unwrap) } else { None };
        if let Some(issued) = issued { if !last.is_some_and(|row| row.kind == "identifier" && row.name.as_deref() == Some(issued)) { return false; } }
        let argument_row = if only { Some(unwrap(&arguments[0])) } else { None };
        let slice = argument_row.filter(|row| row.kind == "call").map(|row| unwrap(req(&row.callee)));
        let argv = slice.filter(|row| row.kind == "member" && is_name(row, "slice")).map(|row| unwrap(req(&row.object)));
        let valid = argv.is_some_and(|row| row.kind == "member" && is_name(row, "argv") && intrinsic(scope, identifier(req(&row.object)).unwrap_or_default()) == Value::Process)
            && argument_row.is_some_and(|row| args(row).len() == 1 && args(row)[0].kind == "literal" && args(row)[0].value.as_deref() == Some("2"));
        if !valid { return false; }
        validation.terminals += 1;
        return true;
    }
    let row = identifier(req(&expression.callee)).and_then(|name| scope.resolve(name));
    let Some(row) = row.filter(|row| row.kind == Kind::ImportValue && matches!(row.imported.as_deref(), Some("runScriptMain" | "runRepoScriptMain" | "runWorkspaceScriptMain" | "runPolicyOnlyMain" | "runArtifactRustPackageMain" | "runArtifactTypeScriptPackageMain"))) else { return false };
    let _ = row;
    if !args(expression).iter().all(|item| route_router(item, scope, validation) || matches!(value_of(item, scope), Value::Data | Value::Finite)) { return false; }
    validation.terminals += 1;
    true
}

fn test_metadata(expression: &Expr, member: &str, scope: &Scope) -> bool {
    let Some(meta) = expression.object.as_deref() else { return false };
    expression.kind == "member" && is_name(expression, member) && expression.optional != Some(true) && meta.kind == "member" && is_name(meta, "meta") && meta.optional != Some(true)
        && meta.object.as_deref().is_some_and(|object| object.kind == "identifier" && object.name.as_deref() == Some("import")) && scope.resolve("import").is_none()
}

fn test_dependency(expression: &Expr, scope: &Scope) -> bool {
    match expression.kind.as_str() {
        "parenthesized" | "nonnull" => test_dependency(req(&expression.object), scope),
        "literal" => expression.value.as_deref() != Some("undefined"),
        "identifier" => scope.resolve(expression.name.as_deref().unwrap_or_default()).is_some_and(|row| row.kind == Kind::ImportValue && row.module.as_deref() != Some("dynamic-test")),
        "member" => ["dir", "url"].iter().any(|member| test_metadata(expression, member, scope)),
        "array" => expression.elements.as_deref().unwrap_or_default().iter().all(|row| test_dependency(row, scope)),
        "object" => expression.properties.as_deref().unwrap_or_default().iter().all(|row| row.computed != Some(true) && test_dependency(&row.value, scope)),
        _ => false,
    }
}

fn dynamic_path_admitted(path: &str) -> bool {
    if !(path.starts_with("./") || path.starts_with("../")) || path.contains(['\\', '%', '?', '#']) { return false; }
    let mut segments: Vec<&str> = path.split('/').collect();
    while matches!(segments.first(), Some(&"." | &"..")) { segments.remove(0); }
    if segments.iter().any(|segment| segment.is_empty() || *segment == "." || *segment == "..") { return false; }
    segments[..segments.len().saturating_sub(1)].iter().any(|segment| *segment == "🧪️tests" || *segment == "🧪️")
}

fn test_registration(statement: &Statement, scope: &Scope) -> bool {
    let Some(then) = statement.then.as_deref().filter(|then| statement.otherwise.is_none() && then.kind == "block") else { return false };
    let [declaration, invocation] = then.body.as_deref().unwrap_or_default() else { return false };
    let [binding_row] = declaration.declarations.as_deref().unwrap_or_default() else { return false };
    if declaration.kind != "const" || invocation.kind != "expression" { return false; }
    let members = binding_row.pattern.object_bindings.as_deref().unwrap_or_default();
    if binding_row.pattern.defaults || members.len() != 1 || scope.resolve(&members[0].1).is_some() || binding_row.initializer.kind != "unary" || binding_row.initializer.operator.as_deref() != Some("await") { return false; }
    let module = req(&binding_row.initializer.object);
    if module.kind != "call" || !module.callee.as_deref().is_some_and(|callee| callee.kind == "identifier" && callee.name.as_deref() == Some("import")) || scope.resolve("import").is_some() || args(module).len() != 1 { return false; }
    let literal = &args(module)[0];
    let value = literal.value.as_deref().unwrap_or_default();
    if literal.kind != "literal" || !value.starts_with(['"', '\'']) || !dynamic_path_admitted(&inner_literal(value)) { return false; }
    let expression = invocation.expression.as_ref().expect("expression");
    let Some(call) = expression.object.as_deref().filter(|call| expression.kind == "unary" && expression.operator.as_deref() == Some("await") && call.kind == "call") else { return false };
    let nested = Scope::new(Some(scope));
    let local = &members[0].1;
    let defined = nested.define(local, Binding { kind: Kind::ImportValue, imported: Some(members[0].0.clone()), module: Some("dynamic-test".to_owned()) });
    let arguments = args(call);
    if !defined || !call.callee.as_deref().is_some_and(|callee| callee.kind == "identifier" && callee.name.as_deref() == Some(local)) || arguments.len() != 3 || !test_metadata(&arguments[0], "vitest", &nested) { return false; }
    arguments[1..].iter().all(|item| test_dependency(item, &nested))
}

fn single_router_declaration(declaration: &semio_framework_ecma_syntax::program::Declaration, scope: &Scope, validation: &mut Validation) -> bool {
    route_router(&declaration.initializer, scope, validation) && !declaration.pattern.destructured && !declaration.pattern.defaults && declaration.pattern.names.len() == 1 && scope.initialize(&declaration.pattern.names[0], binding(Kind::Router))
}

fn main_guard_body(row: &Statement, scope: &Scope, validation: &mut Validation) -> bool {
    let nested = Scope::new(Some(scope));
    let rows = branch_rows(row.then.as_deref().expect("then"));
    if !prebind(&rows, &nested) { return false; }
    for statement in &rows {
        if statement.kind == "const" {
            for declaration in statement.declarations.as_deref().unwrap_or_default() {
                if !single_router_declaration(declaration, &nested, validation) { return false; }
            }
        } else if !terminal(statement, &nested, validation, true, None) { return false; }
    }
    row.otherwise.is_none()
}

/// 🚦️ Recognizes only value-bound, lexically scoped command routing; `max_delegation_statements` bounds a command method body. Cancellation yields `false`.
pub fn command_router_module(content: &str, max_delegation_statements: usize, cancelled: &dyn Fn() -> bool) -> bool {
    let Some(rows) = program(content, cancelled) else { return false };
    let scope = Scope::new(None);
    let mut validation = Validation::default();
    let (mut environment_defaults, mut test_registrations) = (0usize, 0usize);
    for row in &rows {
        if row.kind != "import" { continue; }
        for import in row.imports.as_deref().unwrap_or_default() {
            let kind = if import.runtime { Kind::ImportValue } else { Kind::ImportType };
            if !scope.define(&import.local, Binding { kind, imported: Some(import.imported.clone()), module: Some(import.module.clone()) }) { return false; }
        }
    }
    let others: Vec<Statement> = rows.iter().filter(|row| row.kind != "import").cloned().collect();
    if !prebind(&others, &scope) { return false; }
    for row in &rows {
        match row.kind.as_str() {
            "import" => continue,
            "class" => {
                let base = identifier(row.base.as_ref().expect("base"));
                let base_row = base.and_then(|name| scope.resolve(name));
                let Some(name) = row.name.as_deref().filter(|name| !name.is_empty()) else { return false };
                if !base_row.is_some_and(|row| row.kind == Kind::ImportValue && matches!(row.imported.as_deref(), Some("BundleScript" | "Script"))) || !scope.initialize(name, binding(Kind::Class)) { return false; }
                let Some(method) = row.body.as_deref().and_then(|body| body.first()) else { return false };
                let parameters = method.parameters.as_deref().unwrap_or_default();
                if parameters.iter().any(|pattern| pattern.defaults || pattern.destructured) { return false; }
                let Some(method_scope) = parameter_scope(&scope, parameters) else { return false };
                if !route_block(method.body.as_deref().unwrap_or_default(), &method_scope, &mut validation, false, false, max_delegation_statements) { return false; }
                validation.classes.insert(name.to_owned());
            }
            "const" => {
                for declaration in row.declarations.as_deref().unwrap_or_default() {
                    if route_router(&declaration.initializer, &scope, &mut validation) {
                        if declaration.pattern.destructured || declaration.pattern.defaults || declaration.pattern.names.len() != 1 || !scope.initialize(&declaration.pattern.names[0], binding(Kind::Router)) { return false; }
                    } else if value_of(&declaration.initializer, &scope) == Value::Module || !define(&declaration.pattern, &declaration.initializer, &scope) { return false; }
                }
            }
            "if" => {
                let expression = row.expression.as_ref().expect("expression");
                let condition = unwrap(expression);
                if test_metadata(expression, "vitest", &scope) {
                    let first = test_registrations == 0;
                    test_registrations += 1;
                    if !first || !test_registration(row, &scope) { return false; }
                    continue;
                }
                if condition.kind == "member" && import_meta_member(condition, "main", &scope) {
                    if !main_guard_body(row, &scope, &mut validation) { return false; }
                    continue;
                }
                if !environment_guard(expression, &scope) || row.otherwise.is_some() { return false; }
                let rows = branch_rows(row.then.as_deref().expect("then"));
                let first = environment_defaults == 0;
                if rows.len() != 1 || !environment(&rows[0], &scope) { return false; }
                environment_defaults += 1;
                if !first || validation.terminals != 0 { return false; }
            }
            _ => {
                if environment(row, &scope) {
                    let first = environment_defaults == 0;
                    environment_defaults += 1;
                    if !first || validation.terminals != 0 { return false; }
                    continue;
                }
                if !terminal(row, &scope, &mut validation, false, None) { return false; }
            }
        }
    }
    validation.terminals == 1 && validation.classes.iter().all(|name| validation.wired.contains(name))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
