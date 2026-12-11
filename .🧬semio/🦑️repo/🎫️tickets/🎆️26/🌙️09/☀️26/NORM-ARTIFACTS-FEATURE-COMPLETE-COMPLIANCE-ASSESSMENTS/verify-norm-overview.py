import importlib.util
import json
import sqlite3
import sys
from pathlib import Path

import jsonschema
from tree_sitter import Language, Parser
import tree_sitter_rust


def generated_sections(parser, data):
    pending = [parser.parse(data).root_node]
    sections = []
    while pending:
        node = pending.pop()
        pending.extend(reversed(node.named_children))
        if node.type != "struct_expression":
            continue
        name = node.child_by_field_name("name")
        if name is None or name.text != b"SpecTraceSection":
            continue
        fields = {}
        for field in node.child_by_field_name("body").named_children:
            key = field.child_by_field_name("field").text.decode()
            fields[key] = field.child_by_field_name("value")
        labels = fields["title"].child_by_field_name("arguments").named_children
        rows = fields["rows"].named_children[0]
        sections.append((json.loads(fields["id"].text), tuple(json.loads(label.text) for label in labels),
                         [int(index.text) for index in rows.named_children]))
    return sections

def main():
    root, generator, schema, *args = map(Path, sys.argv[1:])
    spec = importlib.util.spec_from_file_location("trace_codegen", generator)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    validator = jsonschema.Draft7Validator(json.loads(schema.read_text()))
    parser = Parser(Language(tree_sitter_rust.language()))
    db = sqlite3.connect(":memory:")
    files = sorted(root.glob("*/🏅️standards/*/🪆️subsets/*/🧭️spec-trace/🔣️.json"))
    assert len(files) == 15
    structured = []
    for path in files:
        source = path.read_text()
        trace = json.loads(source)
        validator.validate(trace)
        code = trace["code"]
        generated = path.with_name("🦀️.rs")
        assert generated.read_text() == module.render_rust(trace), f"{code} stale Rust twin"
        panel = path.parent.parent / "✏️editor/📌️panels/📚️catalogue/🦀️.rs"
        editor = path.parent.parent / "✏️editor/🦀️.rs"
        for rust_file in (generated, panel, editor):
            tree = parser.parse(rust_file.read_bytes())
            assert not tree.root_node.has_error, rust_file
        sections = trace["sections"]
        indices = {spec_id: index for index, spec_id in enumerate(trace["specIds"])}
        expected = [
            ("spec-trace-" + section["id"], (section["title"]["en"], section["title"]["de"]),
             [indices[spec_id] for spec_id in section["specIds"]])
            for section in sections
        ]
        assert generated_sections(parser, generated.read_bytes()) == expected, code
        roster, covered, total, gaps, placed_gaps = db.execute("""
            WITH declared(id) AS (SELECT value FROM json_each(?, '$.specIds')),
            memberships(id) AS
              (SELECT member.value FROM json_each(?, '$.sections') AS section,
              json_each(section.value, '$.specIds') AS member),
            gaps(id) AS
              (SELECT json_extract(value, '$.id') FROM json_each(?, '$.items')
               WHERE json_extract(value, '$.realisation.kind') = 'not-modelled')
            SELECT (SELECT count(*) FROM declared),
                   (SELECT count(DISTINCT id) FROM memberships JOIN declared USING(id)),
                   (SELECT count(*) FROM memberships),
                   (SELECT count(*) FROM gaps),
                   (SELECT count(DISTINCT id) FROM gaps JOIN memberships USING(id))
        """, (source, source, source)).fetchone()
        assert roster == covered and gaps == placed_gaps, code
        assert all(row in trace["specIds"] for section in sections for row in section["specIds"]), code
        assert "spec_trace_section_tables" in panel.read_text(), code
        structured.append(code)
        print(f"{code}: {len(sections)} sections, {covered} trace rows, {total - covered} cross-references, {gaps} uncovered requirements exposed")
    for path in args:
        assert not parser.parse(path.read_bytes()).root_node.has_error, path
    print(f"Verified schema and generated Rust for all {len(files)} standards. Structured catalogues: {len(structured)}.")


if __name__ == "__main__":
    main()
