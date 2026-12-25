import math,datetime as dt
R,D=math.radians,math.degrees
LAT,LON,H=39.742476,-105.1786,1830.14
def sun(utc,dT=67.0):
    d=(utc-dt.datetime(2000,1,1,12)).total_seconds()/86400+dT/86400
    T=d/36525
    a=1.00000261+0.00000562*T; e=0.01671123-0.00004392*T; I=R(-0.00001531-0.01294668*T)
    L=100.46457166+35999.37244981*T; w=102.93768193+0.32327364*T
    M=R((L-w+180)%360-180); E=M
    for _ in range(10): E-=(E-e*math.sin(E)-M)/(1-e*math.cos(E))
    xp,yp=a*(math.cos(E)-e),a*math.sqrt(1-e*e)*math.sin(E)
    r=math.hypot(xp,yp); lam=D(math.atan2(yp,xp))+w
    lam=lam+180
    om=R(125.04452-1934.136261*T); Ls=R(280.4665+36000.7698*T)
    pA=5029.0966/3600*T
    dpsi=(-17.20*math.sin(om)-1.32*math.sin(2*Ls))/3600; deps=(9.20*math.cos(om)+0.57*math.cos(2*Ls))/3600
    lam=R(lam+pA+dpsi-20.4898/3600/r)
    eps=R(23.4392911-0.0130042*T+deps)
    ra=math.atan2(math.cos(eps)*math.sin(lam),math.cos(lam)); dec=math.asin(math.sin(eps)*math.sin(lam))
    du=(utc-dt.datetime(2000,1,1,12)).total_seconds()/86400; Tu=du/36525
    gast=280.46061837+360.98564736629*du+0.000387933*Tu*Tu+dpsi*math.cos(eps)
    hour=R(gast+LON)-ra
    return ra,dec,hour,r
def horiz(utc,refr=True):
    ra,dec,h,r=sun(utc); phi=R(LAT)
    u=math.atan(0.99664719*math.tan(phi)); x=math.cos(u)+H/6378140*math.cos(phi); y=0.99664719*math.sin(u)+H/6378140*math.sin(phi)
    xi=R(8.794/3600/r)
    da=math.atan2(-x*math.sin(xi)*math.sin(h),math.cos(dec)-x*math.sin(xi)*math.cos(h))
    dec2=math.atan2((math.sin(dec)-y*math.sin(xi))*math.cos(da),math.cos(dec)-x*math.sin(xi)*math.cos(h)); h2=h-da
    el=D(math.asin(math.sin(phi)*math.sin(dec2)+math.cos(phi)*math.cos(dec2)*math.cos(h2)))
    az=(D(math.atan2(math.sin(h2),math.cos(h2)*math.sin(phi)-math.tan(dec2)*math.cos(phi)))+180)%360
    if refr: el+=820/1010*283/(273+11)*1.02/(60*math.tan(R(el+10.3/(el+5.11))))
    return az,el
def geo_alt(utc):
    ra,dec,h,r=sun(utc); phi=R(LAT)
    return D(math.asin(math.sin(phi)*math.sin(dec)+math.cos(phi)*math.cos(dec)*math.cos(h))),D((h+math.pi)%(2*math.pi)-math.pi)
def utc(day,minutes): return dt.datetime(2003,10,day)+dt.timedelta(minutes=minutes+420)
def root(f,lo,hi):
    s=f(lo)>0
    for _ in range(50):
        m=(lo+hi)/2
        if (f(m)>0)==s: lo=m
        else: hi=m
    return lo
az,el=horiz(utc(17,750.5)); print("az %.4f el %.4f"%(az,el))
for day in (16,17,18):
    noon=root(lambda m: geo_alt(utc(day,m))[1],600,800)
    ri=root(lambda m: geo_alt(utc(day,m))[0]+0.8333,200,600)
    se=root(lambda m: geo_alt(utc(day,m))[0]+0.8333,900,1200)
    print(day,"noon %.3f rise %.3f set %.3f"%(noon,ri,se))
