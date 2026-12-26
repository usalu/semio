import sys
def sub(path, old, new, count=1):
    s = open(path, encoding='utf-8').read()
    n = s.count(old)
    assert n == count, (path, old, n)
    open(path, 'w', encoding='utf-8').write(s.replace(old, new))
