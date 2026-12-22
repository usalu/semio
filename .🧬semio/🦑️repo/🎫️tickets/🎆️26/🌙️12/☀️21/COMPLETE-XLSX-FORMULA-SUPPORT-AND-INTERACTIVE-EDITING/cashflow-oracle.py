"""Produce Excel cash-flow fixture values using NumPy Financial and SciPy."""
import json
from pathlib import Path
import sys
import numpy_financial as financial
from scipy.optimize import brentq

def array(xs):
    return "{" + ",".join(str(x) for x in xs) + "}"

rows = []
def add(formula, result):
    rows.append(dict(formula=formula, result=result if isinstance(result, str) else float(result)))

for values in ([-100, 125], [-100, 60, 60], [-100, 70], [-100, 0, 144], [100, -121], [-100, 5, 10, 120]):
    add(f"IRR({array(values)})", financial.irr(values))
add("IRR({-100,230,-132},0.08)", 0.1)
add("IRR({-100,230,-132},0.25)", 0.2)
add("IRR({0,5,10})", "#NUM!")
add("IRR({-100,110},-1)", "#NUM!")
for values, finance, reinvest in (([-100,50,80],0.1,0.12),([-100,0,130],0.1,0.07),([-120000,39000,30000,21000,37000,46000],0.1,0.12),([-10,20,-30,40],-0.1,0.3)):
    add(f"MIRR({array(values)},{finance},{reinvest})", financial.mirr(values,finance,reinvest))
add("MIRR({0,1,1},0.1,0.2)", "#DIV/0!")
for values, days, rate in (([-100,125],[100,465],0.1),([-100,100],[100,465],0.12),([-100,70],[100,465],-0.15),([-1000,400,700],[40100,40400,40830],0.01),([-1000,400,700],[40100,40830,40400],0.01),([-100,120],[100.75,465.1],0.12)):
    start = int(days[0])
    def npv(rate):
        return sum(value / (1 + rate) ** ((int(day) - start) / 365) for value, day in zip(values, days))
    add(f"XIRR({array(values)},{array(days)})", brentq(npv, -0.75, 4))
    add(f"XNPV({rate},{array(values)},{array(days)})", npv(rate))
add("XIRR({-100,150},{365,100})", "#NUM!")
add("XIRR({-100,150},{100})", "#NUM!")
add('XNPV(0.1,{-100,150},{100,"x"})', "#VALUE!")
add("XIRR({-100,150},{100,100})", "#NUM!")
for periods, payment, present, future, start, guess in ((48,-200,8000,0,0,0.01),(12,-100,1000,0,1,0.1),(8,0,-100,500,0,0.1),(3,-20,100,0,0,-0.1),(10,-100,1000,0,0,0.01),(30,-20,500,100,1,0.1),(360,-1600,250000,0,0,0.01)):
    def residual(rate):
        growth = (1 + rate) ** periods
        ratio = (growth - 1) / rate if rate else periods
        return present * growth + payment * (1 + rate * start) * ratio + future
    root = 0 if residual(0) == 0 else financial.rate(periods,payment,present,future,start,guess,tol=1e-12,maxiter=300)
    add(f"RATE({periods},{payment},{present},{future},{start},{guess})", root)
add("RATE(0,-100,1000)", "#NUM!")
add("RATE(10,100,1000)", "#NUM!")
add("RATE(12,-100,1000,0,2)", "#NUM!")
p = Path(sys.argv[1])
p.write_text(json.dumps(rows, indent=2) + "\n")
print(f"Wrote {len(rows)} cash flow rows")
