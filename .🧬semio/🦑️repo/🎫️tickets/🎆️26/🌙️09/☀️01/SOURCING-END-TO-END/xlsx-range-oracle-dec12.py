import csv, re, sys

def cell(value):
    match = re.fullmatch(r'\$?([A-Za-z]+)\$?([1-9][0-9]*)', value)
    assert match
    col = 0
    for char in match.group(1).upper(): col = col * 26 + ord(char) - ord('A') + 1
    return int(match.group(2)), col - 1

with open(sys.argv[1], newline='', encoding='utf-8') as stream:
    for formula, fr, fc, lr, lc, op, scalar in csv.reader(stream, delimiter='\t'):
        reference = formula.split(op, 1)[0] if op in formula else formula
        first, last = map(cell, reference.split(':'))
        assert (min(first[0],last[0]), min(first[1],last[1]), max(first[0],last[0]), max(first[1],last[1])) == tuple(map(int, (fr, fc, lr, lc)))
print('stdlib range bounds passed')
