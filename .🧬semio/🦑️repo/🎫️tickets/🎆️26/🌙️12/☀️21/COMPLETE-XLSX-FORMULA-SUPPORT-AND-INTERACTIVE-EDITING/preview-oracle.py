import formulas

formula = formulas.Parser().ast("=A2+2")[1].compile()
assert float(formula(1)) == 3.0
for expression, expected in [("=1+2*3", 7), ("=SUM(1,2,3)", 6), ("=AVERAGE(1,2,3)", 2)]:
    assert float(formulas.Parser().ast(expression)[1].compile()()) == expected

for expression, expected in [("=25%*200",50), ("=1.2e+2+3",123), ("=MIN(4,-2,7)",-2), ("=MAX(4,-2,7)",7), ("=PRODUCT(2,3,4)",24), ("=COUNT(2,3,4)",3), ("=ABS(-4)",4)]:
    assert float(formulas.Parser().ast(expression)[1].compile()()) == expected, expression

for expression, expected in [("=ROUND(2.675,2)",2.68), ("=ROUND(-2.5,0)",-3), ("=ROUNDUP(-12.31,1)",-12.4), ("=ROUNDDOWN(-12.39,1)",-12.3), ("=ROUND(1234,-2)",1200)]:
    assert float(formulas.Parser().ast(expression)[1].compile()()) == expected, expression

for expression, expected in [("=SUM(A1:A5)",6),("=AVERAGE(A1:A5)",3),("=MIN(A1:A5)",2),("=MAX(A1:A5)",4),("=PRODUCT(A1:A5)",8),("=COUNT(A1:A5)",2),("=SUMSQ(A1:A5)",20),("=MEDIAN(A1:A5)",3)]:
    compiled = formulas.Parser().ast(expression)[1].compile()
    import numpy as np
    assert float(compiled(np.array([[2],[None],[4],[None],[None]], dtype=object))) == expected, expression

for expression, expected in [("=SQRT(9)",3),("=POWER(2,3)",8),("=MOD(-5,3)",1),("=TRUNC(-5/2)",-2),("=SIGN(-4)",-1),("=INT(-1.2)",-2),("=TRUNC(-123.456,2)",-123.45),("=TRUNC(-1.2)",-1),("=PI()",3.141592653589793),("=EXP(0)",1),("=LN(1)",0),("=LOG10(1000)",3)]:
    assert float(formulas.Parser().ast(expression)[1].compile()()) == expected, expression

for expression, expected in [("=SIN(0)",0),("=COS(0)",1),("=TAN(0)",0),("=ASIN(0)",0),("=ACOS(1)",0),("=ATAN(0)",0),("=SINH(0)",0),("=COSH(0)",1),("=TANH(0)",0),("=LOG(1000)",3),("=LOG(8,2)",3),("=DEGREES(PI())",180),("=RADIANS(180)",3.141592653589793)]:
    assert abs(float(formulas.Parser().ast(expression)[1].compile()()) - expected) <= 1e-14 * max(1, abs(expected)), expression

for expression, expected in [("=SUMSQ(2,3,4)",29),("=MEDIAN(1,3,2)",2),("=MEDIAN(1,2)",1.5),("=MEDIAN(5,1,7,3)",4),("=AVERAGEA(1,2,3)",2)]:
    assert float(formulas.Parser().ast(expression)[1].compile()()) == expected, expression
