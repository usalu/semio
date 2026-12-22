import json
from pathlib import Path
from scipy.stats import norm, lognorm, expon, weibull_min, gamma as gamma_dist, poisson, chi2, beta as beta_dist, t as student_t, f as fisher_f, binom, nbinom
from scipy.special import gamma, gammaln, erf, erfc
import mpmath as mp
mp.mp.dps = 60
items = [
 ("NORM.DIST(2,1,2,1)", norm.cdf(2,1,2)), ("NORMDIST(2,1,2,0)", norm.pdf(2,1,2)),
 ("NORM.S.DIST(-10,1)", norm.cdf(-10)), ("NORMSDIST(1)", norm.cdf(1)),
 ("NORM.S.DIST(0,0)", norm.pdf(0)), ("NORM.INV(0.975,1,2)", norm.ppf(.975,1,2)),
 ("NORMINV(0.025,1,2)", norm.ppf(.025,1,2)), ("NORM.S.INV(1E-300)", norm.ppf(1e-300)),
 ("NORMSINV(0.5)", norm.ppf(.5)), ("NORM.S.INV(0.5000000000000001)", norm.ppf(.5000000000000001)), ("NORM.S.INV(5E-324)", norm.ppf(5e-324)), ("LOGNORM.DIST(2,0.5,0.75,1)", lognorm.cdf(2,.75,scale=__import__('math').exp(.5))),
 ("LOGNORM.DIST(2,0.5,0.75,0)", lognorm.pdf(2,.75,scale=__import__('math').exp(.5))),
 ("LOGNORMDIST(2,0.5,0.75)", lognorm.cdf(2,.75,scale=__import__('math').exp(.5))),
 ("LOGNORM.INV(0.9,0.5,0.75)", lognorm.ppf(.9,.75,scale=__import__('math').exp(.5))),
 ("LOGINV(0.9,0.5,0.75)", lognorm.ppf(.9,.75,scale=__import__('math').exp(.5))),
]
items += [(f"NORM.S.DIST({z},1)", norm.cdf(z)) for z in [-37, -30, -15, -7, -3, -1, 0, 1, 3, 7, 10]]
items += [(f"NORM.S.INV({p})", norm.ppf(p)) for p in [1e-320, 1e-300, 1e-50, 1e-10, 1e-5, 0.1, 0.2, 0.49, 0.5000000000000001, 0.9, 0.99999, 0.9999999999]]
items += [("EXPON.DIST(2,0.5,1)",expon.cdf(2,scale=2)), ("EXPONDIST(2,0.5,0)",expon.pdf(2,scale=2)),
 ("EXPON.DIST(1E-12,0.5,1)",expon.cdf(1e-12,scale=2)), ("EXPON.DIST(0,0.5,0)",expon.pdf(0,scale=2)),
 ("WEIBULL.DIST(2,1.5,3,1)",weibull_min.cdf(2,1.5,scale=3)), ("WEIBULL(2,1.5,3,0)",weibull_min.pdf(2,1.5,scale=3)),
 ("WEIBULL.DIST(0,1,3,0)",weibull_min.pdf(0,1,scale=3)), ("WEIBULL.DIST(0,2,3,0)",weibull_min.pdf(0,2,scale=3)),
 ("WEIBULL.DIST(1E-10,2,3,1)",weibull_min.cdf(1e-10,2,scale=3)), ("WEIBULL.DIST(100,2,3,1)",weibull_min.cdf(100,2,scale=3))]
items += [(f"GAMMA({x})", gamma(x)) for x in [0.1, 0.5, 1, 1.0000000000000002, 2, 5, 20, 171, -0.5, -2.5, -170.5]]
items += [(f"GAMMALN({x})", float(mp.loggamma(mp.mpf(x))) if x == 1.0000000000000002 else gammaln(x)) for x in [0.1, 0.5, 1, 1.0000000000000002, 2, 5, 100]]
items += [("GAMMALN.PRECISE(3.5)", gammaln(3.5))]
items += [("GAMMALN(5E-324)", float(mp.loggamma(mp.mpf(5e-324))))]
for x, shape, scale in [(1e-15,16,1),(1e-8,.1,2),(.2,.5,1),(1,1,2),(5,2.5,3),(50,50,1),(1000,1000,1),(10000,10000,1)]:
    density = gamma_dist.pdf(x,shape,scale=scale)
    if shape >= 1000:
        a, t, b = map(mp.mpf, (shape, x, scale))
        precise = float(mp.exp((a-1)*mp.log(t/b)-t/b-mp.loggamma(a)-mp.log(b)))
        assert abs(precise-density) <= abs(precise)*2e-10
        density = precise
    items += [(f"GAMMA.DIST({x},{shape},{scale},1)", gamma_dist.cdf(x,shape,scale=scale)), (f"GAMMADIST({x},{shape},{scale},0)", density)]
items += [("GAMMA.DIST(0,1,2,0)",gamma_dist.pdf(0,1,scale=2)),("GAMMA.DIST(0,2,2,1)",gamma_dist.cdf(0,2,scale=2))]
for shape in [.01, .1, .5, 1, 2, 15, 16, 50, 100, 1000, 10000]:
    for multiplier in [.01, .5, .95, 1.05, 2, 10]:
        x = shape * multiplier
        density = gamma_dist.pdf(x,shape)
        if shape >= 1000:
            a, t = map(mp.mpf, (shape, x))
            density = float(mp.exp((a-1)*mp.log(t)-t-mp.loggamma(a)))
        items.extend([(f"GAMMA.DIST({x},{shape},1,1)", gamma_dist.cdf(x,shape)), (f"GAMMA.DIST({x},{shape},1,0)", density)])
items += [("ERF(1E-12)",erf(1e-12)), ("ERF.PRECISE(-0.5)",erf(-.5)), ("ERFC(1)",erfc(1)),
 ("ERFC.PRECISE(10)",erfc(10)), ("ERFC(-3)",erfc(-3)), ("PHI(0)",norm.pdf(0)), ("PHI(10)",norm.pdf(10)),
 ("GAUSS(-1)",norm.cdf(-1)-.5), ("GAUSS(1E-12)",float(mp.erf(mp.mpf(1e-12)/mp.sqrt(2))/2)),
 ("ERF(5,5.00001)",float(mp.erf(mp.mpf(5.00001))-mp.erf(mp.mpf(5)))),
 ("ERF(-5.00001,-5)",float(mp.erf(mp.mpf(-5))-mp.erf(mp.mpf(-5.00001)))),
 ("ERF(1,1.0000000000000002)",float(mp.erf(mp.mpf(1.0000000000000002))-mp.erf(1)))]
items += [("POISSON.DIST(2.9,3,1)",poisson.cdf(2,3)),("POISSON(2.9,3,0)",poisson.pmf(2,3)),
 ("POISSON.DIST(5,100,1)",poisson.cdf(5,100)),("POISSON.DIST(0,0,1)",1), ("POISSON.DIST(2,0,0)",0),
 ("CHISQ.DIST(3,4.9,1)",chi2.cdf(3,4)), ("CHISQ.DIST(3,4,0)",chi2.pdf(3,4)),
 ("CHISQ.DIST.RT(200,2)",chi2.sf(200,2)), ("CHIDIST(3,4)",chi2.sf(3,4)),
 ("CHISQ.DIST.RT(0,4)",1), ("CHISQ.DIST(0,2,0)",.5)]
for mean in [.1, 1, 10, 100, 1000, 9999]:
    for events in [0, int(mean), min(9999,int(mean*1.5)+1)]:
        mass = poisson.pmf(events,mean)
        if mean >= 1000:
            a, m = map(mp.mpf, (events, mean))
            mass = float(mp.exp(a*mp.log(m)-m-mp.loggamma(a+1)))
        items.extend([(f"POISSON.DIST({events},{mean},1)",poisson.cdf(events,mean)), (f"POISSON.DIST({events},{mean},0)",mass)])
for degrees in [1, 2, 4, 50, 1000, 20000]:
    for multiplier in [.1, 1, 2]:
        x=degrees*multiplier
        items.extend([(f"CHISQ.DIST({x},{degrees},1)",chi2.cdf(x,degrees)), (f"CHISQ.DIST.RT({x},{degrees})",chi2.sf(x,degrees))])
items += [("POISSON.DIST(100000,0,1)",1), ("POISSON.DIST(100000,0,0)",0), ("CHISQ.DIST.RT(0,20002)",1), ("CHISQ.DIST(0,20002,0)",0)]
items += [("BETA.DIST(0.5,2,3,1)",beta_dist.cdf(.5,2,3)),("BETA.DIST(0.5,2,3,0)",beta_dist.pdf(.5,2,3)),
 ("BETADIST(0.5,2,3)",beta_dist.cdf(.5,2,3)), ("BETA.DIST(3,2,3,1,1,5)",beta_dist.cdf(3,2,3,loc=1,scale=4)),
 ("BETADIST(3,2,3,1,5)",beta_dist.cdf(3,2,3,loc=1,scale=4)), ("BETA.DIST(0,1,3,0)",beta_dist.pdf(0,1,3)),
 ("BETA.DIST(1,3,1,0)",beta_dist.pdf(1,3,1)), ("BETA.INV(0.5,2,3)",beta_dist.ppf(.5,2,3)),
 ("BETAINV(0.9,2,3,1,5)",beta_dist.ppf(.9,2,3,loc=1,scale=4)), ("BETA.INV(1,2,3)",1),
 ("BETA.INV(1E-100,2,3)",beta_dist.ppf(1e-100,2,3)), ("BETA.DIST(0.5,100,100,1)",beta_dist.cdf(.5,100,100))]
for a,b in [(.05,.05),(.1,2),(2,.1),(.5,100),(100,.5),(2,3),(20,50),(100,100)]:
    for x in [.001,.1,.5,.9,.999]:
        items.extend([(f"BETA.DIST({x},{a},{b},1)",beta_dist.cdf(x,a,b)), (f"BETA.DIST({x},{a},{b},0)",beta_dist.pdf(x,a,b))])
for a,b in [(.1,2),(2,.1),(2,3),(20,50),(100,100)]:
    for p in [1e-12,.01,.5,.99,1-1e-12]:
        items.append((f"BETA.INV({p},{a},{b})",beta_dist.ppf(p,a,b)))
items += [("BETA.DIST(1E-100,0.5,2,1)",float(mp.betainc(mp.mpf("0.5"),2,0,mp.mpf(1e-100),regularized=True))),
 ("BETA.DIST(0.9999999999999999,2,5,0)",float(mp.exp(mp.log(mp.mpf(1-2**-53)) + 4*mp.log1p(-mp.mpf(1-2**-53)) - mp.log(mp.beta(2,5))))),
 ("BETA.INV(1E-300,2,3)",beta_dist.ppf(1e-300,2,3))]
items += [("T.DIST(1,4.9,1)",student_t.cdf(1,4)), ("T.DIST(-1,4,1)",student_t.cdf(-1,4)), ("T.DIST(1,4,0)",student_t.pdf(1,4)),
 ("T.DIST.RT(-1,4)",student_t.sf(-1,4)), ("T.DIST.2T(1,4)",2*student_t.sf(1,4)),
 ("TDIST(1,4,1.9)",student_t.sf(1,4)), ("TDIST(1,4,2)",2*student_t.sf(1,4)),
 ("T.DIST.RT(1E+200,1)",float(mp.atan(1/mp.mpf(1e200))/mp.pi))]
for degrees in [1,2,5,30,200]:
    for value in [-10,-2,-.01,0,.01,2,10,1e100]:
        items.extend([(f"T.DIST({value},{degrees},1)",student_t.cdf(value,degrees)), (f"T.DIST.RT({value},{degrees})",student_t.sf(value,degrees)), (f"T.DIST({value},{degrees},0)",student_t.pdf(value,degrees))])
for a,b in [(.05,100),(100,.05)]:
    for probability in [.01,.5,.99]:
        items.append((f"BETA.INV({probability},{a},{b})",beta_dist.ppf(probability,a,b)))
items += [("T.INV(0.975,4.9)",student_t.ppf(.975,4)), ("T.INV(0.025,4)",student_t.ppf(.025,4)),
 ("T.INV(0.5,4)",0), ("T.INV.2T(0.05,4)",student_t.isf(.025,4)), ("TINV(0.05,4)",student_t.isf(.025,4)),
 ("T.INV.2T(1,4)",0), ("T.INV(1E-100,1)",float(-1/mp.tan(mp.pi*mp.mpf(1e-100)))),
 ("T.INV.2T(1E-300,1)",float(1/mp.tan(mp.pi*mp.mpf(1e-300)/2))),
 ("T.INV(0.5000000000000001,1)",float(mp.tan(mp.pi*(mp.mpf(.5000000000000001)-mp.mpf("0.5"))))),
 ("CONFIDENCE.NORM(0.05,2,25)",norm.isf(.025)*2/5), ("CONFIDENCE(0.05,2,25.9)",norm.isf(.025)*2/5),
 ("CONFIDENCE.T(0.05,2,25)",student_t.isf(.025,24)*2/5),
 ("CONFIDENCE.NORM(1E-300,1,1)",norm.isf(5e-301)),
 ("CONFIDENCE.T(1E-100,2,2)",float((1/mp.tan(mp.pi*mp.mpf(1e-100)/2))*mp.sqrt(2)))]
for degrees in [1,2,5,30,200]:
    for probability in [1e-12,.01,.25,.5,.75,.99,1-1e-12]:
        items.append((f"T.INV({probability},{degrees})",student_t.ppf(probability,degrees) if probability != .5 else 0))
    for probability in [1e-12,.01,.5,1]:
        items.append((f"T.INV.2T({probability},{degrees})",student_t.isf(probability/2,degrees) if probability != 1 else 0))
with mp.workdps(400):
    tiny=mp.mpf(5e-324)
    items.append(("CONFIDENCE.NORM(5E-324,1,1)",float(mp.sqrt(2)*mp.erfinv(1-tiny))))
items += [("F.DIST(1,4.9,5.9,1)",fisher_f.cdf(1,4,5)), ("F.DIST(1,4,5,0)",fisher_f.pdf(1,4,5)),
 ("F.DIST.RT(1,4,5)",fisher_f.sf(1,4,5)), ("FDIST(1,4,5)",fisher_f.sf(1,4,5)),
 ("F.INV(0.95,4,5)",fisher_f.ppf(.95,4,5)), ("F.INV.RT(0.05,4,5)",fisher_f.isf(.05,4,5)), ("FINV(0.05,4,5)",fisher_f.isf(.05,4,5)),
 ("F.INV(0,4,5)",0), ("F.INV.RT(1,4,5)",0), ("F.DIST(0,2,5,0)",1),
 ("F.DIST.RT(1E+200,2,1)",float(mp.sqrt(1/(1+2*mp.mpf(1e200))))),
 ("F.INV.RT(1E-100,2,1)",float((1/mp.mpf(1e-100)**2-1)/2))]
for d1,d2 in [(1,1),(1,5),(2,30),(10,10),(30,100),(200,200)]:
    for value in [.01,.1,1,10,100]:
        items.extend([(f"F.DIST({value},{d1},{d2},1)",fisher_f.cdf(value,d1,d2)),(f"F.DIST.RT({value},{d1},{d2})",fisher_f.sf(value,d1,d2)),(f"F.DIST({value},{d1},{d2},0)",fisher_f.pdf(value,d1,d2))])
    for probability in [1e-12,.01,.5,.99,1-1e-12]:
        items.append((f"F.INV({probability},{d1},{d2})",fisher_f.ppf(probability,d1,d2)))
items += [("F.DIST.RT(1E+308,2,1)",float(mp.sqrt(1/(1+2*mp.mpf(1e308))))), ("F.INV(1E-300,2,2)",1e-300), ("F.INV(1E-300,1,2)",0)]
items += [("BINOM.DIST(1.9,5.9,0.5,1)",binom.cdf(1,5,.5)), ("BINOMDIST(2,5,0.5,0)",binom.pmf(2,5,.5)),
 ("BINOM.DIST(0,-0.2,0.5,1)",1), ("BINOM.DIST.RANGE(5,0.5,2)",binom.pmf(2,5,.5)),
 ("BINOM.DIST.RANGE(5,0.5,4,3)",0), ("BINOM.INV(5,0.5,0.1875)",1), ("CRITBINOM(5,0.5,0.5)",2),
 ("BINOM.INV(100000,0,0.5)",0), ("BINOM.INV(100000,1,0.5)",100000)]
for trials in [0,1,5,20,100]:
    for chance in [0,.01,.5,.99,1]:
        for successes in sorted(set([0,trials//2,trials])):
            items.extend([(f"BINOM.DIST({successes},{trials},{chance},1)",binom.cdf(successes,trials,chance)), (f"BINOM.DIST({successes},{trials},{chance},0)",binom.pmf(successes,trials,chance))])
        for alpha in [.123,.51,.987]:
            items.append((f"BINOM.INV({trials},{chance},{alpha})",binom.ppf(alpha,trials,chance)))
for trials,chance,low,high in [(5,.5,1,3),(100,.99,0,2),(100,.01,98,100),(100,.5,45,55)]:
    q=mp.mpf(chance)
    mass=sum(mp.binomial(trials,k)*q**k*(1-q)**(trials-k) for k in range(low,high+1))
    items.append((f"BINOM.DIST.RANGE({trials},{chance},{low},{high})",float(mass)))
items.append(("BINOM.DIST(0,100,1E-18,1)",float((1-mp.mpf(1e-18))**100)))
items.append(("BINOM.INV(100,0.5,0.5)",50))
items += [("GAMMA.INV(0.5,2,3)",gamma_dist.ppf(.5,2,scale=3)), ("GAMMAINV(0.95,2,3)",gamma_dist.ppf(.95,2,scale=3)),
 ("GAMMA.INV(0,2,3)",0), ("CHISQ.INV(0.95,4.9)",chi2.ppf(.95,4)), ("CHISQ.INV.RT(0.05,4)",chi2.isf(.05,4)),
 ("CHIINV(1E-300,2)",float(-2*mp.log(mp.mpf(1e-300)))), ("CHISQ.INV.RT(1,2)",0),
 ("CHISQ.INV(1E-100,1)",float(2*mp.erfinv(mp.mpf(1e-100))**2)),
 ("GAMMA.INV(1E-200,0.5,1E+308)",float(mp.erfinv(mp.mpf(1e-200))**2*mp.mpf(1e308))),
 ("NEGBINOM.DIST(2,3,0.5,1)",nbinom.cdf(2,3,.5)), ("NEGBINOMDIST(2,3,0.5)",nbinom.pmf(2,3,.5)),
 ("NEGBINOM.DIST(-0.2,3.9,0.5,1)",nbinom.cdf(0,3,.5)), ("NEGBINOM.DIST(0,3,1,1)",1),
 ("NEGBINOM.DIST(2,3,1,0)",0)]
for successes in [1,2,5,20,100]:
    for chance in [.01,.5,.99]:
        for failures in [0,1,10,99]:
            items.extend([(f"NEGBINOM.DIST({failures},{successes},{chance},1)",nbinom.cdf(failures,successes,chance)), (f"NEGBINOM.DIST({failures},{successes},{chance},0)",nbinom.pmf(failures,successes,chance))])
for shape in [.05,.5,1,5,30]:
    for probability in [1e-12,.01,.5,.99,1-1e-12]:
        items.append((f"GAMMA.INV({probability},{shape},2)",gamma_dist.ppf(probability,shape,scale=2)))
fixture = {"cases":[{"formula":s,"expected":float(v),"relativeTolerance":2e-12} for s,v in items], "errors":[{"formula":s,"expected":"#NUM!"} for s in ["NORM.DIST(1,0,0,1)","NORM.INV(0,0,1)","NORM.S.INV(1)","LOGNORM.DIST(0,0,1,1)","LOGNORM.INV(0.5,0,0)"]]}
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["EXPON.DIST(-1,1,1)","EXPONDIST(1,0,1)","WEIBULL.DIST(-1,2,3,1)","WEIBULL(1,0,3,1)","WEIBULL.DIST(1,2,0,1)"]]
fixture["errors"].append({"formula":"WEIBULL.DIST(0,0.5,3,0)","expected":"#NUM!"})
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["GAMMA(0)","GAMMA(-2)","GAMMALN(0)","GAMMALN(-0.5)","GAMMA.DIST(-1,2,3,1)","GAMMADIST(1,0,3,1)","GAMMA.DIST(1,2,0,1)","GAMMA.DIST(0,0.5,3,0)"]]
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["POISSON.DIST(-1,2,1)","POISSON(1,-1,0)","CHISQ.DIST(-1,2,1)","CHISQ.DIST(1,0,1)","CHISQ.DIST(0,1,0)","CHISQ.DIST.RT(1,0)","CHISQ.DIST(1,10000000001,1)"]]
fixture["unsupported"] = ["POISSON.DIST(10000,1,1)", "CHISQ.DIST(1,20002,1)", "BETA.DIST(0.5,101,2,1)", "BETA.INV(0.5,0.01,2)"]
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["BETA.DIST(-1,2,3,1)","BETA.DIST(0.5,0,3,1)","BETA.DIST(0.5,2,0,1)","BETA.DIST(0,0.5,2,0)","BETA.INV(-0.1,2,3)","BETA.INV(0,2,3)","BETA.INV(1.1,2,3)","BETA.DIST(1,2,3,1,2,2)"]]
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["T.DIST(1,0,1)","T.DIST.RT(1,0)","T.DIST.2T(-1,4)","TDIST(-1,4,1)","TDIST(1,4,3)"]]
fixture["unsupported"].append("T.DIST(1,201,1)")
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["T.INV(0,4)","T.INV(1,4)","T.INV.2T(0,4)","T.INV.2T(1.1,4)","TINV(0.5,0)","CONFIDENCE.NORM(0,1,2)","CONFIDENCE.NORM(1,1,2)","CONFIDENCE.NORM(0.1,0,2)","CONFIDENCE.T(0.1,1,0)","T.INV(5E-324,1)","T.INV.2T(5E-324,1)"]]
fixture["errors"].append({"formula":"CONFIDENCE.T(0.1,1,1)","expected":"#DIV/0!"})
fixture["unsupported"].extend(["T.INV(0.5,201)","CONFIDENCE.T(0.1,1,202)"])
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["F.DIST(-1,4,5,1)","F.DIST(1,0,5,1)","F.DIST(0,1,5,0)","F.INV(1,4,5)","F.INV(-0.1,4,5)","F.INV.RT(0,4,5)","F.INV.RT(1.1,4,5)","F.INV.RT(1E-200,2,1)"]]
fixture["unsupported"].append("F.DIST(1,201,2,1)")
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["BINOM.DIST(6,5,0.5,1)","BINOM.DIST(1,5,-0.1,1)","BINOM.DIST.RANGE(5,0.5,6)","BINOM.INV(5,0.5,0)","BINOM.INV(5,0.5,1)","CRITBINOM(5,0.5,-0.1)"]]
fixture["unsupported"].extend(["BINOM.DIST(50,101,0.5,1)", "BINOM.INV(1,0.2,0.8)"])
fixture["errors"] += [{"formula":s,"expected":"#NUM!"} for s in ["GAMMA.INV(1,2,3)","GAMMA.INV(-0.1,2,3)","GAMMA.INV(0.5,0,3)","CHISQ.INV(1,2)","CHISQ.INV.RT(0,2)","NEGBINOM.DIST(0,0,0.5,0)","NEGBINOM.DIST(2,3,0,1)"]]
fixture["unsupported"].extend(["GAMMA.INV(0.5,31,1)","CHISQ.INV(0.5,61)","NEGBINOM.DIST(100,1,0.5,1)"])
p=next(Path("✏️s").rglob("🧫️fixtures/🧮️draft-preview/🔣️.json")).parent.parent/"📊️distributions.json"
data = fixture
lines = ["{"]
for index, (key, values) in enumerate(data.items()):
    lines.append("  " + json.dumps(key) + ": [")
    lines.extend("    " + json.dumps(value, separators=(",", ":")) + ("," if position + 1 < len(values) else "") for position, value in enumerate(values))
    lines.append("  ]" + ("," if index + 1 < len(data) else ""))
lines.append("}")
p.write_text("\n".join(lines) + "\n")
