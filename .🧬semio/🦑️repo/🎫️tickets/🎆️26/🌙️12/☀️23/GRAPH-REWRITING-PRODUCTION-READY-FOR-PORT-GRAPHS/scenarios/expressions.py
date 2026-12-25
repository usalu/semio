"""🔤️ Independent evaluator of the rule expression language (expression-language.md): total, `None` is null."""
import math
import re

TOKEN = re.compile(r"\s*(?:(\d+(?:\.\d+)?)|'([^']*)'|\"([^\"]*)\"|`([^`]*)`|\$(\w+)|(!=|<=|>=|[=<>+\-*/%().,\[\]])|([A-Za-z_]\w*))")


def number(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool)


def same(a, b):
    return a == b and (number(a) == number(b)) and type(a) is not type(None) or a is None and b is None


def order(op, a, b):
    if not (number(a) and number(b) or isinstance(a, str) and isinstance(b, str)):
        return False
    return {"<": a < b, "<=": a <= b, ">": a > b, ">=": a >= b}[op]


def arithmetic(op, a, b):
    if op == "+" and isinstance(a, str) and isinstance(b, str):
        return a + b
    if not (number(a) and number(b)) or op in "/%" and b == 0:
        return None
    return a + b if op == "+" else a - b if op == "-" else a * b if op == "*" else a / b if op == "/" else math.fmod(a, b)


FUNCTIONS = {
    "min": min, "max": max, "abs": abs, "floor": math.floor, "ceil": math.ceil,
    "round": lambda v: math.floor(abs(v) + 0.5) * (1 if v >= 0 else -1),
    "length": len, "contains": lambda a, b: b in a, "startsWith": lambda a, b: a.startswith(b), "endsWith": lambda a, b: a.endswith(b),
}


def evaluate(text, parameters, read, degree):
    tokens, at = [], 0
    text = text.rstrip()
    while at < len(text):
        found = TOKEN.match(text, at)
        at = found.end()
        kind = found.lastindex
        value = found[kind]
        tokens.append((("num", "str", "str", "name", "param", "sym", "word")[kind - 1], value))
    tokens.append(("end", ""))
    position = [0]

    def peek():
        kind, value = tokens[position[0]]
        return value.lower() if kind == "word" else value if kind == "sym" else None

    def take():
        position[0] += 1
        return tokens[position[0] - 1]

    def eat(*words):
        if peek() in words:
            found = peek()
            take()
            return found
        return None

    def disjunction():
        value = conjunction()
        while eat("or"):
            other = conjunction()
            value = value is True or other is True
        return value

    def conjunction():
        value = negation()
        while eat("and"):
            other = negation()
            value = value is True and other is True
        return value

    def negation():
        if eat("not"):
            value = negation()
            return not value if isinstance(value, bool) else None
        return comparison()

    def comparison():
        value = additive()
        op = eat("=", "!=", "<", "<=", ">", ">=", "in")
        if op is None:
            return value
        if op == "in":
            assert eat("[")
            options = [additive()]
            while eat(","):
                options.append(additive())
            assert eat("]")
            return any(same(value, o) for o in options)
        other = additive()
        return same(value, other) if op == "=" else not same(value, other) if op == "!=" else order(op, value, other)

    def additive():
        value = term()
        while op := eat("+", "-"):
            value = arithmetic(op, value, term())
        return value

    def term():
        value = factor()
        while op := eat("*", "/", "%"):
            value = arithmetic(op, value, factor())
        return value

    def factor():
        if eat("-"):
            value = factor()
            return -value if number(value) else None
        if eat("("):
            value = disjunction()
            assert eat(")")
            return value
        kind, value = take()
        if kind == "num":
            return float(value)
        if kind == "str":
            return value
        if kind == "param":
            return parameters.get(value)
        if value.lower() in ("true", "false", "null"):
            return {"true": True, "false": False, "null": None}[value.lower()]
        if eat("("):
            if value == "degree":
                var = take()[1]
                assert eat(")")
                return degree(var)
            arguments = [disjunction()]
            while eat(","):
                arguments.append(disjunction())
            assert eat(")")
            if value == "coalesce":
                return next((a for a in arguments if a is not None), None)
            try:
                return FUNCTIONS[value](*arguments)
            except (TypeError, AttributeError):
                return None
        assert eat(".")
        return read(value, take()[1])

    result = disjunction()
    assert tokens[position[0]][0] == "end", text
    return result
