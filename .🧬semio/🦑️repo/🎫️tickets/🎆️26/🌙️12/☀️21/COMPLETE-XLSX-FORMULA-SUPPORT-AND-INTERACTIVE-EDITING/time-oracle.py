"""🕰️ Check numeric worksheet time functions with formulas 1.3.4."""
import formulas

cases = {
    '=TIME(25,61,61)': 0.0847337962962963,
    '=TIME(-1,60,0)': 0,
    '=HOUR(0.75)': 18,
    '=MINUTE(0.75)': 0,
    '=SECOND(0.500011574074)': 1,
    '=DAYS(3.9,1.1)': 2,
}
for expression, expected in cases.items():
    actual = formulas.Parser().ast(expression)[1].compile()()
    assert abs(float(actual) - expected) < 1e-10, (expression, actual, expected)
for expression in ('=TIME(0,-1,0)', '=TIME(32768,0,0)', '=HOUR(-0.2)', '=DAYS(-1,1)', '=DAYS(-0.2,0)'):
    assert str(formulas.Parser().ast(expression)[1].compile()()) == '#NUM!', expression
