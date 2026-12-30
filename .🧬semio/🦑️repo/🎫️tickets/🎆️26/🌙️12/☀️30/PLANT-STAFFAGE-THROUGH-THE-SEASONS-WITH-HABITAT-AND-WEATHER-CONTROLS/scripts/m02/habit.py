"""🎛️ Replaces the 1:50 habit line of a plant script: habit.py <script> '<object literal body>'."""
import re, sys
p, body = sys.argv[1], sys.argv[2]
s = open(p).read()
s = re.sub(r'const habit: Habit = \{[^\n]*\n', 'const habit: Habit = { ' + body + ' };\n', s, count=1)
open(p, 'w').write(s)
