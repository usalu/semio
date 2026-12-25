# 🧮️ Rule expression language

Replaces the Jack expression text in `condition` and assignment `expression`. Jack only knows `var.prop = literal`, `!=`, `AND` and `OR`.

Crate `semio-s-trinity-rewriting-expression` in `♻️rewriting/🔨️modules/🔤️expression-language`, depending only on the engine crate and its value types.

## Text

| Precedence, low to high | Operators |
|---|---|
| 1 | `or` |
| 2 | `and` |
| 3 | `not` |
| 4 | `=` `!=` `<` `<=` `>` `>=` `in` |
| 5 | `+` `-` |
| 6 | `*` `/` `%` |
| 7 | unary `-` |

- Operands: numbers, `'text'`, `"text"`, `true`, `false`, `null`, `var.property`, `var.port.property`, `$parameter`, `[a, b]` as the right side of `in`, brackets.
- Names that are not plain identifiers are quoted with backticks. Keywords ignore case.
- A `-` directly before a number (spaces allowed) is its sign: `-1` is a literal, `-(1)` and `-x.p` are negations. The sign does not count towards the depth.
- Comparisons and `in` do not chain: `a = b = c` needs brackets. `not` cannot be the operand of a tighter operator: `a = not b` needs brackets.
- A number is not followed directly by a letter, digit, `_` or `.`. Texts know the escapes `\\`, `\'`, `\"`, `\n`, `\r`, `\t`. A backtick inside backticks is doubled; empty names are refused.
- Functions, a closed set: `degree(var)`, `min`, `max`, `abs`, `floor`, `ceil`, `round`, `sin`, `cos`, `length`, `contains`, `startsWith`, `endsWith`, `coalesce`.

## Semantics: evaluation is total

- An absent property is `null`. `x.p = null` tests absence.
- `=` and `!=` compare across types and never fail. Ordering of different types is `false`.
- Arithmetic on anything but numbers gives `null`, except `+` on two texts, which joins them. Division by zero and overflow give `null`.
- Only `true` is true for `not`, `and`, `or` and conditions, and logic always gives a boolean. An assignment of `null` removes the property.
- Evaluation cannot abort a run.

## Limits

At most 4,096 bytes of text, 512 tokens, nesting depth 32 (brackets, calls, lists and prefix operators, not operator chains). Exceeding one is a diagnostic. No function recurses deeper than the depth limit.

`print` of a hand-built tree reads back only if its text is within the limits and it holds no list or object literal and no non-finite number.

`Scope` variables carry `properties` and `ports` (`name`, `properties`). `suggest` offers `id`, `kind`, `direction` and the port's properties after `var.port.`. Ports and port properties highlight as properties.

## Interface

```rust
pub fn parse(text: &str) -> Result<Expression, SyntaxError>;   // SyntaxError { code, start, end }, byte offsets
pub fn print(expression: &Expression) -> String;               // canonical text, parse(print(e)) == e for every e that came from text
pub fn rename(text: &str, from: &str, to: &str) -> Result<String, SyntaxError>;
pub fn suggest(text: &str, offset: usize, scope: &Scope) -> Vec<Suggestion>;
pub fn tokens(text: &str) -> Vec<TokenSpan>;                   // for highlighting, also on unfinished text
```

The engine's `Expression` gains `Call { function: Function, arguments: Vec<Expression> }`, `In { value, options }`, `Degree { var }`, `PortProperty { var, port, property }` and the total semantics above. `PropertyMissing` and `TypeMismatch` disappear as evaluation errors.
