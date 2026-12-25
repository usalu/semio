"""🔮️ Independent oracle for the rule expression language, built on lark.

Writes (`--write`) or verifies the generated sections `trees`, `pairs` and `values` of the vectors, and checks that every
text of the hand-written `errors` section is rejected. Usage: python 🐍️.py [--write] with lark installed outside the repository.
"""

import json
import math
import pathlib
import sys

from lark import Lark, Transformer, v_args
from lark.exceptions import LarkError

VECTORS = pathlib.Path(__file__).resolve().parents[2] / "🧫️vectors" / "🔣️.json"

GRAMMAR = r"""
?start: disjunction
?disjunction: conjunction | disjunction OR conjunction -> binary
?conjunction: negation | conjunction AND negation -> binary
?negation: NOT negation -> invert | comparison
?comparison: sum | sum COMPARE sum -> binary | sum IN "[" [items] "]" -> membership
?sum: product | sum PLUS product -> binary
?product: unary | product TIMES unary -> binary
?unary: PLUS unary -> negate | primary
?primary: NUMBER -> number
        | STRING -> string
        | TRUE -> true
        | FALSE -> false
        | NULL -> null
        | PARAMETER -> parameter
        | variable "." name -> property
        | variable "." name "." name -> port
        | DEGREE "(" variable ")" -> degree
        | FUNCTION "(" items ")" -> call
        | "(" disjunction ")" -> group
items: disjunction ("," disjunction)*
variable: IDENTIFIER | QUOTED
name: IDENTIFIER | QUOTED | OR | AND | NOT | IN | TRUE | FALSE | NULL | DEGREE | FUNCTION

OR.3: /or(?![A-Za-z0-9_])/i
AND.3: /and(?![A-Za-z0-9_])/i
NOT.3: /not(?![A-Za-z0-9_])/i
IN.3: /in(?![A-Za-z0-9_])/i
TRUE.3: /true(?![A-Za-z0-9_])/i
FALSE.3: /false(?![A-Za-z0-9_])/i
NULL.3: /null(?![A-Za-z0-9_])/i
DEGREE.2: /degree(?=[ \t\r\n]*\()/
FUNCTION.2: /(min|max|abs|floor|ceil|round|sin|cos|length|contains|startsWith|endsWith|coalesce)(?=[ \t\r\n]*\()/
IDENTIFIER: /[A-Za-z_][A-Za-z0-9_]*/
QUOTED: /`([^`]|``)+`/
PARAMETER: /\$([A-Za-z_][A-Za-z0-9_]*|`([^`]|``)+`)/
NUMBER: /[0-9]+(\.[0-9]+)?([eE][+-]?[0-9]+)?(?![A-Za-z0-9_.])/
STRING: /'([^'\\]|\\[\\'"nrt])*'|"([^"\\]|\\[\\'"nrt])*"/
COMPARE: "!=" | "<=" | ">=" | "=" | "<" | ">"
PLUS: "+" | "-"
TIMES: "*" | "/" | "%"
%ignore /[ \t\r\n]+/
"""

OPERATORS = {
    "or": "or", "and": "and", "=": "equal", "!=": "notEqual", "<": "less", "<=": "lessEqual", ">": "greater",
    ">=": "greaterEqual", "+": "add", "-": "subtract", "*": "multiply", "/": "divide", "%": "modulo",
}
ARITY = {name: (1, 1) for name in ["abs", "floor", "ceil", "round", "sin", "cos", "length"]}
ARITY |= {name: (2, 2) for name in ["contains", "startsWith", "endsWith"]}
ARITY |= {name: (1, math.inf) for name in ["min", "max", "coalesce"]}


class Bare(dict):
    """🔢️ A number literal not yet wrapped in brackets, which a minus folds into."""


def unescape(body):
    result, characters = "", iter(body)
    for character in characters:
        if character == "\\":
            character = next(characters)
            character = {"n": "\n", "r": "\r", "t": "\t"}.get(character, character)
        result += character
    return result


def spelled(token):
    return token[1:-1].replace("``", "`") if token.startswith("`") else str(token)


@v_args(inline=True)
class Tree(Transformer):
    """🌳️ Builds the engine's wire shape."""

    def binary(self, left, operator, right):
        return {"binary": {"operator": OPERATORS[operator.lower()], "left": left, "right": right}}

    def invert(self, _, operand):
        return {"unary": {"operator": "not", "operand": operand}}

    def negate(self, sign, operand):
        if sign != "-":
            raise LarkError("unary plus")
        if isinstance(operand, Bare):
            return {"literal": -operand["literal"]}
        return {"unary": {"operator": "negate", "operand": operand}}

    def membership(self, value, _, options=None):
        return {"in": {"value": value, "options": options or []}}

    def items(self, *items):
        return list(items)

    def number(self, token):
        value = float(token)
        if not math.isfinite(value):
            raise LarkError("not finite")
        return Bare(literal=value)

    def string(self, token):
        return {"literal": unescape(token[1:-1])}

    def true(self, _):
        return {"literal": True}

    def false(self, _):
        return {"literal": False}

    def null(self, _):
        return {"literal": None}

    def variable(self, token):
        if token.lower() in ("and", "or", "not", "in", "true", "false", "null"):
            raise LarkError("reserved word")
        return spelled(token)

    def name(self, token):
        return spelled(token)

    def parameter(self, token):
        return {"parameter": spelled(token[1:])}

    def property(self, variable, name):
        return {"property": {"var": variable, "property": name}}

    def port(self, variable, port, name):
        return {"port": {"var": variable, "port": port, "property": name}}

    def degree(self, _, variable):
        return {"degree": {"var": variable}}

    def call(self, function, arguments):
        least, most = ARITY[str(function)]
        if not least <= len(arguments) <= most:
            raise LarkError("argument count")
        return {"call": {"function": str(function), "arguments": arguments}}

    def group(self, inner):
        return dict(inner)


PARSER = Lark(GRAMMAR, parser="earley", lexer="dynamic")


def parse(text):
    try:
        return json.loads(json.dumps(Tree().transform(PARSER.parse(text))))
    except LarkError as error:
        raise ValueError(str(error)) from error


PRECEDENCE = ["or", "and", "=", "!=", "<", "<=", ">", ">=", "+", "-", "*", "/", "%"]

TREES = [
    "1", "2.5", "1e3", "1.5E-7", "-4", "- 4", "--4", "-(4)", "-(-4)", "-a.x", "- -a.x",
    "'leaf'", '"leaf"', "''", "'a\\'b\\\"c\\\\d\\ne\\rf\\tg'", '"it\'s"', "'世界😀'",
    "true", "FALSE", "Null", "$label", "$`two words`", "$`a``b`", "$and",
    "a.x", "_a1._b2", "`my node`.`a.b`", "`and`.or", "a.in", "a.`x``y`", "degree.x", "min.max",
    "degree(a)", "degree (`my node`)", "min(1)", "min(1, a.x, $y)", "max(1, 2, 3)", "abs(-1)", "floor(a.x)", "ceil(a.x)",
    "round(a.x)", "length(a.name)", "contains(a.name, 'x')", "startsWith(a.name, 'x')", "endsWith(a.name, 'x')",
    "coalesce(a.x, a.y, 0)", "abs(min(1, abs(2)))",
    "a.x in []", "a.x in [1]", "a.x in [1, 'b', $c, d.e]", "-a.x in [1]", "a.x + 1 in [2]", "not a.x in [1]",
    "a.x in [1] and b.y in [2]", "a.x in [1 + 2, 3 = 3]", "(a.x in [1]) = true", "a.x in [1 in [1]]",
    "not a.x", "not not a.x", "not a.x = 1", "(not a.x) = 1", "not a.x and b.y", "not (a.x and b.y)",
    "a.x and not b.y", "a.x or not not b.y",
    "-a.x * 2", "-(a.x * 2)", "2 * -a.x", "1 - -1", "1 --1", "(1 + 2) * 3", "1 + (2 * 3)", "1 - (2 - 3)", "(1 - 2) - 3",
    "(a.x = 1) = (b.y = 2)", "((((a.x))))", "  a.x\t=\r\n1  ", "a . x", "a.x=1 AND b.y=2 oR c.z=3",
    "a.x + 2 * $step < 10 or not a.locked",
    "sin(1)", "cos(a.x) * sin($t)", "a.p.k", "`my node`.`in-1`.kind", "a.in.direction = 'in'", "a.p.k in [b.p.k]", "degree(a) + a.degree.x",
]

VALUES = [
    "1 + 2 * 3", "(1 + 2) * 3", "2 - 3 - 4", "8 / 4 / 2", "7 % 3", "-7 % 3", "7 % -3", "7.5 % 2", "1 / 0", "-1 / 0", "0 / 0",
    "5 % 0", "1e308 * 10", "1e308 + 1e308", "-1e308 - 1e308", "'a' + 'b'", "'a' + 1", "1 + 'a'", "null + 1", "true + true",
    "'b' - 'a'", "-'a'", "- -3", "-null", "not true", "not false", "not null", "not 1", "not 'true'",
    "1 = 1", "1 = 1.0", "1 = '1'", "1 != '1'", "null = null", "null != 0", "'a' = 'A'", "a.missing = null", "a.missing != null",
    "1 < 2", "2 <= 2", "3 > 2", "2 >= 3", "'a' < 'b'", "'a' >= 'b'", "'a' < 1", "1 >= 'a'", "null < 1", "null <= null",
    "true < false", "a.missing > 0",
    "true and true", "true and false", "false or true", "false or false", "true or false and false",
    "(true or false) and false", "not false and false", "null and true", "1 or true", "null or false", "true and null",
    "abs(-2.5)", "abs('a')", "floor(-2.5)", "ceil(-2.5)", "round(2.4)", "round(2.5)", "round(-2.5)", "sin(0)", "cos(0)", "sin(1)", "cos('a')",
    "min(3, 1, 2)", "max(3, 1, 2)", "min(1, 'a')", "max(a.missing, 1)", "length('abc')", "length('éü')", "length(1)",
    "contains('node', 'od')", "contains('node', 1)", "startsWith('node', 'no')", "endsWith('node', 'no')", "startsWith(1, 'no')",
    "coalesce(null, null, 5)", "coalesce(null)", "coalesce(false, true)", "a.p.k", "not a.missing",
    "1 in [1, 2]", "3 in [1, 2]", "'1' in [1]", "null in [null]", "a.missing in [null]", "1 in []", "1 + 1 in [2]",
]


def apply(function, values):
    """🧰️ The functions as the engine's README states them."""
    numbers = all(isinstance(value, float) for value in values)
    texts = all(isinstance(value, str) for value in values)
    if function == "coalesce":
        return next((value for value in values if value is not None), None)
    if function in ("min", "max"):
        return (min if function == "min" else max)(values) if numbers else None
    if function == "length":
        return float(len(values[0])) if texts else None
    if function == "contains":
        return values[1] in values[0] if texts else None
    if function in ("startsWith", "endsWith"):
        return (values[0].startswith if function == "startsWith" else values[0].endswith)(values[1]) if texts else None
    if not numbers:
        return None
    value = values[0]
    half_away = lambda number: math.copysign(math.floor(abs(number) + 0.5), number)
    return float({"abs": abs, "floor": math.floor, "ceil": math.ceil, "round": half_away, "sin": math.sin, "cos": math.cos}[function](value))


def evaluate(tree):
    """🧠️ Total evaluation as the specification states it; only literals and the absent `a.missing`."""
    (form, body), = tree.items()
    number = lambda value: isinstance(value, float)
    finite = lambda value: value if math.isfinite(value) else None
    same = lambda left, right: type(left) is type(right) and left == right
    if form == "literal":
        return body
    if form in ("property", "port"):
        return None
    if form == "call":
        return apply(body["function"], [evaluate(argument) for argument in body["arguments"]])
    if form == "unary":
        operand = evaluate(body["operand"])
        if body["operator"] == "not":
            return operand is not True
        return -operand if number(operand) else None
    if form == "in":
        value = evaluate(body["value"])
        return any(same(value, evaluate(option)) for option in body["options"])
    operator, left, right = body["operator"], evaluate(body["left"]), evaluate(body["right"])
    if operator == "equal":
        return same(left, right)
    if operator == "notEqual":
        return not same(left, right)
    if operator in ("less", "lessEqual", "greater", "greaterEqual"):
        if not (number(left) and number(right) or isinstance(left, str) and isinstance(right, str)):
            return False
        return {"less": left < right, "lessEqual": left <= right, "greater": left > right, "greaterEqual": left >= right}[operator]
    if operator == "and":
        return left is True and right is True
    if operator == "or":
        return left is True or right is True
    if operator == "add" and isinstance(left, str) and isinstance(right, str):
        return left + right
    if not (number(left) and number(right)):
        return None
    if operator in ("divide", "modulo") and right == 0:
        return None
    if operator == "modulo":
        return finite(math.fmod(left, right))
    return finite({"add": left.__add__, "subtract": left.__sub__, "multiply": left.__mul__, "divide": left.__truediv__}[operator](right))


def expected():
    pairs = []
    for first in PRECEDENCE:
        for second in PRECEDENCE:
            text = f"a.p {first} b.q {second} c.r"
            try:
                pairs.append({"text": text, "tree": parse(text)})
            except ValueError:
                pairs.append({"text": text, "tree": None})
    for operator in PRECEDENCE:
        for text in (f"not a.p {operator} b.q", f"-a.p {operator} b.q", f"a.p {operator} b.q in [c.r]", f"a.p in [b.q] {operator} c.r"):
            try:
                pairs.append({"text": text, "tree": parse(text)})
            except ValueError:
                pairs.append({"text": text, "tree": None})
    return {
        "trees": [{"text": text, "tree": parse(text)} for text in TREES],
        "pairs": pairs,
        "values": [{"text": text, "value": evaluate(parse(text))} for text in VALUES],
    }


def expand(text):
    return text if isinstance(text, str) else "".join(part * count for part, count in text)


def main():
    vectors = json.loads(VECTORS.read_text(encoding="utf-8"))
    wanted = expected()
    failures = []
    for case in vectors["errors"]:
        if case["code"] in ("too-long", "too-many-tokens", "too-deep"):
            continue
        try:
            parse(expand(case["text"]))
            failures.append(f"accepted: {case['text']!r}")
        except ValueError:
            pass
    for case in vectors["limits"]:
        parse(expand(case["text"]))
    if "--write" in sys.argv[1:]:
        vectors.update(wanted)
        VECTORS.write_text(json.dumps(vectors, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        failures += [f"section {name} differs" for name, value in wanted.items() if vectors.get(name) != value]
    print("\n".join(failures) if failures else f"oracle: {len(wanted['trees'])} trees, {len(wanted['pairs'])} pairs, {len(wanted['values'])} values, {len(vectors['errors'])} errors agree")
    sys.exit(1 if failures else 0)


main()
