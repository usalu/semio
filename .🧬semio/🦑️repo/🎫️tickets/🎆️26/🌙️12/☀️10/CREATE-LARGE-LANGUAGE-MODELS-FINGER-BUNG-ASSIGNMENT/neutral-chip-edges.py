"""🧹 Removes the heading ladder from the Print class: every chip edge is neutral (semio-chrome-border-normal).

Run from the repo root: python3 <ticket>/neutral-chip-edges.py
"""
import pathlib
import re

latex = pathlib.Path("🧰️framework/🛍️products/📓️print/🖋️latex")
window = latex / "semio-window.sty"
table = latex / "semio-table.sty"


def replace(text, old, new, count=1):
    found = text.count(old)
    if found != count:
        raise SystemExit(f"expected {count} occurrence(s), found {found}: {old[:80]!r}")
    return text.replace(old, new)


def cut(text, start, end):
    i = text.index(start)
    j = text.index(end, i)
    return text[:i] + text[j:]


w = window.read_text(encoding="utf-8")

w = replace(w, """% 🎨 Horizontal chip edges are neutral like every horizontal edge; only the
% vertical edges carry the chip's edge colour.
\\newcommand{\\semio@chip@edges}[2]{%""", """% 🎨 Chip edges are neutral like every other edge of a frame.
\\newcommand{\\semio@chip@edges}[1]{%""")
w = replace(w, "\\semio@chip@edge{l}{#1}{\\rlap{\\textcolor{#2}{", "\\semio@chip@edge{l}{#1}{\\rlap{\\textcolor{semio-chrome-border-normal}{")
w = replace(w, "\\hfil\\textcolor{#2}{\\rule{\\semio@stroke@hairline}{\\semio@chip@h}}}}}%", "\\hfil\\textcolor{semio-chrome-border-normal}{\\rule{\\semio@stroke@hairline}{\\semio@chip@h}}}}}%")
w = replace(w, """% 🏷️ Arguments: inner edges (letters t b l r), fill colour, edge colour, label inset, content.
\\newcommand{\\semio@chip@box}[5]{%
  \\sbox{\\semio@chip@slot}{\\begingroup#5\\endgroup}%
  \\setlength{\\semio@chip@w}{\\dimexpr\\wd\\semio@chip@slot+#4+#4\\relax}%
  \\hbox to \\semio@chip@w{%
    \\rlap{\\semio@chip@fill{#2}{\\semio@chip@w}{\\semio@chip@h}}%
    \\semio@chip@edges{#1}{#3}%""", """% 🏷️ Arguments: inner edges (letters t b l r), fill colour, label inset, content.
\\newcommand{\\semio@chip@box}[4]{%
  \\sbox{\\semio@chip@slot}{\\begingroup#4\\endgroup}%
  \\setlength{\\semio@chip@w}{\\dimexpr\\wd\\semio@chip@slot+#3+#3\\relax}%
  \\hbox to \\semio@chip@w{%
    \\rlap{\\semio@chip@fill{#2}{\\semio@chip@w}{\\semio@chip@h}}%
    \\semio@chip@edges{#1}%""")
w = replace(w, "\\semio@chip@box{#1}{\\semio@chip@surface}{semio-chrome-border-normal}{\\semio@chip@inset}{%", "\\semio@chip@box{#1}{\\semio@chip@surface}{\\semio@chip@inset}{%")
w = replace(w, "{\\semio@chip@surface}{semio-chrome-border-normal}{\\dimexpr\\semio@chrome@padding", "{\\semio@chip@surface}{\\dimexpr\\semio@chrome@padding")

w = replace(w, """% the section above and therefore neutral, with the title chip at the start and
% the number chip at the end inside it. The chips are in-content, so nothing runs
% below the chip row; each chip draws only its inner edges in the ladder colour,
% and the frame's sides are the text column's.""", """% the section above and therefore neutral, with the title chip at the start and
% the number chip at the end inside it. The chips are in-content, so nothing runs
% below the chip row; each chip draws only its inner edges, neutral like the
% frame, and the frame's sides are the text column's.""")
w = replace(w, """% 🪜 Arguments: vertical edge colour, title, number.
\\newcommand{\\semio@heading@label@color}{semio-chrome-foreground}
\\newcommand{\\semio@heading@frame}[3]{%
  \\sbox{\\semio@chip@title@box}{%
    \\semio@chip@box{rb}{\\semio@chip@surface}{#1}{\\semio@chip@inset}{\\semio@heading@bar@font\\color{\\semio@heading@label@color}#2}%
  }%
  \\sbox{\\semio@chip@number@box}{%
    \\if\\relax\\detokenize{#3}\\relax\\else
      \\semio@chip@box{lb}{\\semio@chip@surface}{#1}{\\semio@chip@inset}{\\semio@heading@bar@font\\color{\\semio@heading@label@color}#3}%""", """% 🪜 Arguments: title, number.
\\newcommand{\\semio@heading@label@color}{semio-chrome-foreground}
\\newcommand{\\semio@heading@frame}[2]{%
  \\sbox{\\semio@chip@title@box}{%
    \\semio@chip@box{rb}{\\semio@chip@surface}{\\semio@chip@inset}{\\semio@heading@bar@font\\color{\\semio@heading@label@color}#1}%
  }%
  \\sbox{\\semio@chip@number@box}{%
    \\if\\relax\\detokenize{#2}\\relax\\else
      \\semio@chip@box{lb}{\\semio@chip@surface}{\\semio@chip@inset}{\\semio@heading@bar@font\\color{\\semio@heading@label@color}#2}%""")
w = replace(w, """\\newcommand{\\semio@heading@bar}[3]{%
  \\if\\relax\\detokenize{#3}\\relax
    \\semio@heading@frame{#1}{#2}{}%
  \\else
    \\semio@hierarchy@path@set{\\csname the#3\\endcsname}%
    \\semio@heading@frame{#1}{#2}{\\semio@kind@number@bare{\\csname the#3\\endcsname}}%""", """\\newcommand{\\semio@heading@bar}[2]{%
  \\if\\relax\\detokenize{#2}\\relax
    \\semio@heading@frame{#1}{}%
  \\else
    \\semio@hierarchy@path@set{\\csname the#2\\endcsname}%
    \\semio@heading@frame{#1}{\\semio@kind@number@bare{\\csname the#2\\endcsname}}%""")

i = w.index("\\newcommand{\\semio@koma@heading@lines}[4]{%")
j = w.index("\\newcommand{\\semio@heading@lines@dispatch}", i)
body = w[i:j]
body = body.replace("\\newcommand{\\semio@koma@heading@lines}[4]{%", "\\newcommand{\\semio@koma@heading@lines}[3]{%")
body = re.sub(r"#([234])", lambda m: "#" + str(int(m.group(1)) - 1), body)
body = body.replace("\\semio@heading@bar{#1}{#2}{}%", "\\semio@heading@bar{#2}{}%", 1)
body = body.replace("\\semio@heading@bar{#1}{#2}{#1}%", "\\semio@heading@bar{#2}{#1}%", 1)
if "\\semio@heading@bar{#2}{}%" not in body or "\\semio@heading@bar{#2}{#1}%" not in body:
    raise SystemExit("heading bar calls not rewritten")
w = w[:i] + body + w[j:]
w = replace(w, "\\semio@koma@heading@lines{#1}{\\csname semio@heading@color@#1\\endcsname}{#4}{#3}%", "\\semio@koma@heading@lines{#1}{#4}{#3}%")

w = replace(w, "\\semio@koma@heading@lines{chapter}{\\semio@heading@color@chapter}{##3}{##2}%", "\\semio@koma@heading@lines{chapter}{##3}{##2}%")
w = replace(w, "\\noexpand\\semio@koma@heading@lines{part}{\\semio@heading@color@part}%", "\\noexpand\\semio@koma@heading@lines{part}%")
w = cut(w, "% 🪜 The heading ladder assigns each brand colour", "\\newcommand{\\semio@heading@installall}{%")
w = replace(w, "\\newcommand{\\semio@heading@installall}{%\n  \\semio@heading@ladder@install\n", "\\newcommand{\\semio@heading@installall}{%\n")
w = cut(w, "% 🎨 Nested paragraphs keep walking the heading ladder", "\\newcommand{\\semio@nest@paragraph}[1]{%")
w = replace(w, "  \\semio@nest@color@resolve\n", "")
w = replace(w, "\\semio@heading@frame{\\semio@nest@color}{#1}{\\semio@kind@number@bare{\\semio@nest@num}}%", "\\semio@heading@frame{#1}{\\semio@kind@number@bare{\\semio@nest@num}}%")

for gone in ("ladder", "nest@color", "heading@rung", "heading@color@"):
    if gone in w:
        raise SystemExit(f"leftover {gone!r}")
window.write_text(w, encoding="utf-8")

t = table.read_text(encoding="utf-8")
t = replace(t, "\\long\\def\\semio@heading@frame##1##2##3{}%", "\\long\\def\\semio@heading@frame##1##2{}%")
table.write_text(t, encoding="utf-8")
print("[DEBUG] neutral chip edges written")
