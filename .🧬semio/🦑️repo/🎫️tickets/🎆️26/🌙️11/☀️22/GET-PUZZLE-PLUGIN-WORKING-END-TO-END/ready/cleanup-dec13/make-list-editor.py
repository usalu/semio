"""🧹 Builds the list-editor cleanup copy from the live test file: the controlled counter and its print, each edit matching once."""
import sys
src = sys.argv[1]
dst = sys.argv[2]
text = open(src, encoding="utf-8").read()
pairs = [
    ("struct Loans{turns:usize,controlled:usize}", "struct Loans{turns:usize}"),
    (" let controlled=editor.requires_original_control();\n", ""),
    ("loans.turns+=1;loans.controlled+=usize::from(controlled);assert!", "loans.turns+=1;assert!"),
    ("loans.controlled+=close.controlled}", "}"),
    (" let mut controlled=0usize;\n", ""),
    ("  controlled+=vec_loans.controlled+paged_loans.controlled;\n", ""),
    (' eprintln!("alias rows needing the original controller: {controlled}");\n', ""),
]
for old, new in pairs:
    n = text.count(old)
    assert n == 1, (n, old)
    text = text.replace(old, new)
open(dst, "w", encoding="utf-8").write(text)
print("written", dst)
