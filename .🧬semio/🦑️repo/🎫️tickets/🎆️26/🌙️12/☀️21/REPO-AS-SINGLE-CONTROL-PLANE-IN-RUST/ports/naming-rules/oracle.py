def comment(case):
    """💬️ Comments inside brackets or definitions: `tokenize` and `ast` for Python, a token pattern for the brace languages."""
    rule, path, text = RULES["comment"], case["path"], case["content"]
    suffix = path.rsplit(".", 1)[-1]
    exempt = tuple(rule["exempt"]) + ("#region", "#endregion", "nolint", "noqa", "type: ignore", "pylint:", "pragma")
    found, todo = [], [0]

    def report(kind, line, comment, inside, own_line):
        body = re.sub(r"^(//|/\*|#)[*! \t]*", "", comment)
        marked = body.startswith("TODO") or (own_line and kind == "inline" and todo[0] == line - 1 and todo[0] > 0)
        if marked:
            todo[0] = line
        if inside and not marked and not body.startswith(exempt):
            found.append(finding(rule[kind], path, line))

    if suffix == "py":
        bodies = [(node.lineno, node.end_lineno) for node in ast.walk(ast.parse(text)) if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef))]
        depth = 0
        for token in tokenize.generate_tokens(io.StringIO(text).readline):
            line = token.start[0]
            if token.type == tokenize.OP and token.string in "([{":
                depth += 1
            elif token.type == tokenize.OP and token.string in ")]}":
                depth -= 1
            elif token.type == tokenize.COMMENT:
                report("inline", line, token.string, depth > 0 or any(first < line <= last for first, last in bodies), not token.line[: token.start[1]].strip())
        return found
    if suffix not in ("rs", "ts", "go", "cs"):
        return found
    strings = {
        "rs": r'''b?r(?P<hashes>#*)"[\s\S]*?"(?P=hashes)|"(?:\\[\s\S]|[^"\\])*"|'(?:\\[^\n]+?|[^\\'\n])\'''',
        "ts": r'''"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|(?:(?<=[=(,] )|(?<=return )|(?<=\())/(?![/*])(?:\\.|\[(?:\\.|[^\]\\])*\]|[^/\\\[\n])+/''',
        "go": r'''"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`[^`]*`''',
        "cs": r'''@"(?:""|[^"])*"|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*\'''',
    }[suffix]
    block = r"/\*(?:(?!/\*|\*/)[\s\S]|/\*(?:(?!\*/)[\s\S])*\*/)*\*/"
    template = r"`|\}" if suffix == "ts" else r"\}"
    pattern = re.compile(rf"(?P<line>//[^\n]*)|(?P<block>{block})|(?P<template>{template})|(?P<string>{strings})|(?P<open>[{{(\[])|(?P<close>[)\]])|(?P<end>;)|(?P<other>[\s\S])")
    frames, head, at = [], "", 0
    while at < len(text):
        match = pattern.match(text, at)
        kind, value, line = match.lastgroup, match.group(), text.count("\n", 0, at) + 1
        at = match.end()
        if kind in ("line", "block"):
            own_line = not text[text.rfind("\n", 0, match.start()) + 1 : match.start()].strip()
            docstring = (value.startswith("/**") and len(value) > 4) or (suffix == "rs" and re.match(r"//!|///(?!/)|/\*!", value)) or (suffix == "cs" and value.startswith("///"))
            member = own_line and frames[-1:] == ["members"]
            report("block" if kind == "block" else "inline", line, value, any(f != "container" for f in frames) and not docstring and not member, own_line)
        elif kind == "template":
            resumes = value == "`" or frames[-1:] == ["template"]
            if value == "}" and frames:
                frames.pop()
            if resumes:
                rest = re.compile(r"(?:\\[\s\S]|\$(?!\{)|[^`\\$])*(`|\$\{)?").match(text, at)
                at = rest.end()
                if rest.group(1) == "${":
                    frames.append("template")
            head = ""
        elif kind == "open":
            opened = "body"
            if value != "[" and "(" not in head:
                if set(head.split()) & set(rule["containers"]):
                    opened = "container"
                elif set(head.split()) & set(rule["memberLists"].get("go" if suffix == "go" else "", [])):
                    opened = "members"
            frames.append(opened)
            head = "" if value == "{" else head + value
        elif kind == "close":
            if frames:
                frames.pop()
            head = head + value if value == ")" else ""
        elif kind == "end":
            head = ""
        elif kind == "other":
            head += value
    return found


