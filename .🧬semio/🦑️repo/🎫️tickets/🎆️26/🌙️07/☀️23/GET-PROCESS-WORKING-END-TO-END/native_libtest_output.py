"""🧪 Recognize libtest successes with authenticated scheduler progress interleaving."""
import re


def normalize_libtest_output(text):
 return re.sub(r"(?m)^(test [A-Za-z0-9_:]+ \.\.\. )Waiting in the scheduler writer queue, position [1-9][0-9]*; no holder record available\r?\n(ok[ \t]*\r?$)", r"\1\2", text)


def passed_libtest_names(text):
 return re.findall(r"(?m)^test ([A-Za-z0-9_:]+) \.\.\. ok[ \t]*\r?$", normalize_libtest_output(text))
