import re
import sqlite3
import sys
from pathlib import Path


def main():
    demo = Path(sys.argv[1]).read_text(encoding="utf-8")
    draw = Path(sys.argv[2]).read_text(encoding="utf-8")
    row = re.compile(
        r'"(\w+)"\s+\{dict=\[\s*'
        r'\{\s*key="\$schema"\s+value\s+\{text="number"\}\s*\}\s*'
        r'\{\s*key="value"\s+value\s+\{decimal=([\d.]+)\}\s*\}\s*\]\}'
    )
    operators = re.findall(
        r'neuron\s+id=\w+\s+neuron-kind=(draw\.[\w.]+)[^\n]*\n'
        r'\s+params \[key:TEXT value:BLOCK\] \{\n(.*?)^\s*\}',
        demo,
        re.DOTALL | re.MULTILINE,
    )
    assert [kind for kind, _ in operators] == ["draw.shape.rect", "draw.style.stroke"]
    authored = [(kind, pin, float(value)) for kind, params in operators for pin, value in row.findall(params)]
    declared = [
        (kind, pin, float(value))
        for pin, kind, value in re.findall(r'number_channel\("(\w+)", "(draw\.[\w.]+)", ([\d.]+)\)', draw)
        if kind in {item[0] for item in operators}
    ]
    assert len(declared) == 9, declared
    with sqlite3.connect(":memory:") as database:
        database.executescript(
            "CREATE TABLE authored(kind,pin,value,PRIMARY KEY(kind,pin));"
            "CREATE TABLE declared(kind,pin,value,PRIMARY KEY(kind,pin));"
        )
        database.executemany("INSERT INTO authored VALUES(?,?,?)", authored)
        database.executemany("INSERT INTO declared VALUES(?,?,?)", declared)
        missing = database.execute("SELECT * FROM declared EXCEPT SELECT * FROM authored").fetchall()
        extra = database.execute("SELECT * FROM authored EXCEPT SELECT * FROM declared").fetchall()
    assert not missing and not extra, {"missing": missing, "extra": extra}
    assert "s1 slider@number->rect@width" in demo
    print(f"{len(authored)} typed defaults match Draw; Width remains wired to the rectangle")


if __name__ == "__main__":
    main()
