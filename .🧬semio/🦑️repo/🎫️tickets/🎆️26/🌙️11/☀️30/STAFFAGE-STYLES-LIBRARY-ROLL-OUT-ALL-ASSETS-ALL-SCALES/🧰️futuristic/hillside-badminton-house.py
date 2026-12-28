"""🛸 Hillside badminton house: a basalt-dark hull of three bridge storeys that step out of the 40 % slope, wrapped in lying ribs of irregular height that turn the corners at one level, few chosen cyan lights, a glass loggia behind every prow, and on the roof a badminton court of light under seven equal cyan pipe arches; a larch veranda, a steel stair and the garden stair climb behind it
@see ./house_studio.py
@see ../🎚️futuristic-scale-rules.md
"""
import math
from house_studio import House, beat
h=House("hillside-badminton-house",dict(D="skin",H="skin",L="skin",V="glass",O="safety-glass",C="glass",M="emerald-steel",G="glass"))
h.consts.update(W=(.08,.1,.15,.25),N=(.04,.05,.08,.2))
h.outline={100:.12,200:.1,500:.05}
ARCH=[-11.1+2.7*i for i in range(7)]
def hoop(z,r=4.3,n=24):
    """🌈 One arch of the court: a plumb foot, a half circle and a plumb foot in one line."""
    ring=[(r*math.cos(math.pi*k/n),13.2+r*math.sin(math.pi*k/n)) for k in range(n+1)]
    return " ".join(f"{x:.3f},{y:.3f},{z:.3f}" for x,y in [(r,12.6)]+ring+[(-r,12.6)])
def along(name,finish,span,deg,t):
    """🕸️ One line along the tunnel, on the arches at the angle `deg`."""
    x,y=4.26*math.cos(math.radians(deg)),13.2+4.26*math.sin(math.radians(deg))
    return f"box house {name}-{deg} {finish} {span} {x-t/2:.3f} {x+t/2:.3f} {y-t/2:.3f} {y+t/2:.3f} -11.1 5.1 v=ef r=body"
arches="\n".join(f"pipe house arch-{i+1} C@emerald-steel 50-500 .07/.08/.11/.17 2 {hoop(z)}" for i,z in enumerate(ARCH))
net="\n".join([along("purlin","C@emerald-steel",s,d,t) for s,t in (("50",.06),("100",.09),("200",.13)) for d in (2,45,90,135,178)]+[along("net","D@net","50",d,.03) for d in (15,30,60,75,105,120,150,165)]+[along("net","D@net","100",d,.045) for d in (22,67,113,158)]+[f"pipe house net-hoop-{i+1} D@net 50 .015 2 {hoop(z+1.35,4.24,12)} v=ef" for i,z in enumerate(ARCH[:-1])])
def light(name,side,z0,z1,y0,y1,last=200,tone="C"):
    """🪟 One chosen window of a bridge wall (side e or w) at its true place, a little larger at 1:200 and 1:500 when it is small."""
    e=side=="e"
    rows=[f"box house frame-{name} L@frame 50 {'4.5 4.52' if e else '-4.52 -4.5'} {y0-.07} {y1+.07} {z0-.07} {z1+.07} f .1"]
    for span,g in zip(("50-100","200","500"),(0,.1,.2) if z1-z0<1 else (0,0,0)):
        if int(span.split("-")[0])<=last: rows.append(f"box house win-{name} {tone}@glass {span} {'4.5 4.5+P' if e else '-4.5-P -4.5'} {y0-g} {y1+g} {z0-g} {z1+g} f .08")
    return "\n".join(rows)
EAST=[("e-g-loggia",-1.9,-1.3,3.9,4.5,500,"C"),("e-u-child",-.1,.7,6.9,8.1,500,"C"),("e-u-bath",2.61,3.41,7.5,8.1,200,"C"),("e-u-hall",4.36,4.96,6.9,8.1,200,"C"),("e-t-loggia",-10.9,-10.3,9.9,10.5,500,"C"),("e-t-living",-7.4,-6.8,10.2,10.8,200,"C"),("e-t-dining",-.9,1.5,9.8,11.1,500,"O"),("e-t-hall",4.36,4.96,9.9,11.1,200,"C")]
WEST=[("w-u-loggia",-4.9,-4.3,6.9,7.5,500,"C"),("w-u-bed",-1.2,-.8,7.3,7.7,100,"C"),("w-u-master",.1,.9,6.9,8.1,500,"C"),("w-u-bath",5.9,6.5,7.5,8.1,200,"C"),("w-u-laundry",7.35,7.95,7.5,8.1,200,"C"),("w-t-loggia",-10.9,-10.3,9.9,10.5,500,"C"),("w-t-living",-7.4,-6.8,9.9,10.5,200,"C"),("w-t-kitchen",-2.1,.9,10.15,11.15,500,"O")]
lights="\n".join(light(n,n[0],*rest) for n,*rest in EAST+WEST)
h.flush="^pane-"
h.cut(f"""
box site base D@soil 50-500 -11 11 -.85 -.35 -18.5 17.1 g
bar site hill-w H@soil 50-500 -11 -4.5 -.35,-18.5 -.35,17.1 10.24-G,17.1 -G,-8.5 -G,-18.5 g
bar site hill-e H@soil 50-500 4.5 11 -.35,-18.5 -.35,17.1 10.24-G,17.1 -G,-8.5 -G,-18.5 g
box site forecourt-soil H@soil 50-500 -4.5 4.5 -.35 -G -18.5 .5 g
bar site core H@soil 50-500 -4.5 4.5 -.35,9 -.35,17.1 10.24-G,17.1 9.04-G,14.1 7-G,9 g
box site street D@asphalt 50-500 -11 11 -G 0 -18.5 -14.5 g
box site street-line C@asphalt 50-100 -11 11 0 K -16.55/-16.56 -16.45/-16.44 g
box site forecourt H@paving 50-500 -4.1 4.1 -G 0 -8.5 .5 g
bar site contour-2-w D@lawn 50-500 -11 -4.5 1.98/1.976/1.96/1.92,-3.55/-3.56/-3.6/-3.7 2.02/2.024/2.04/2.08,-3.45/-3.44/-3.4/-3.3 2.04/2.044/2.08/2.18,-3.45/-3.44/-3.4/-3.3 2/1.996/2/2.02,-3.55/-3.56/-3.6/-3.7 g
bar site contour-2-e D@lawn 50-500 4.5 7 1.98/1.976/1.96/1.92,-3.55/-3.56/-3.6/-3.7 2.02/2.024/2.04/2.08,-3.45/-3.44/-3.4/-3.3 2.04/2.044/2.08/2.18,-3.45/-3.44/-3.4/-3.3 2/1.996/2/2.02,-3.55/-3.56/-3.6/-3.7 g
bar site contour-2-ee D@lawn 50-500 8.2 11 1.98/1.976/1.96/1.92,-3.55/-3.56/-3.6/-3.7 2.02/2.024/2.04/2.08,-3.45/-3.44/-3.4/-3.3 2.04/2.044/2.08/2.18,-3.45/-3.44/-3.4/-3.3 2/1.996/2/2.02,-3.55/-3.56/-3.6/-3.7 g
bar site contour-4-w D@lawn 50-200 -11 -4.5 3.98/3.976/3.96/3.92,1.45/1.44/1.4/1.3 4.02/4.024/4.04/4.08,1.55/1.56/1.6/1.7 4.04/4.044/4.08/4.18,1.55/1.56/1.6/1.7 4/3.996/4/4.02,1.45/1.44/1.4/1.3 g
bar site contour-4-e D@lawn 50-200 4.5 7 3.98/3.976/3.96/3.92,1.45/1.44/1.4/1.3 4.02/4.024/4.04/4.08,1.55/1.56/1.6/1.7 4.04/4.044/4.08/4.18,1.55/1.56/1.6/1.7 4/3.996/4/4.02,1.45/1.44/1.4/1.3 g
bar site contour-4-ee D@lawn 50-200 8.2 11 3.98/3.976/3.96/3.92,1.45/1.44/1.4/1.3 4.02/4.024/4.04/4.08,1.55/1.56/1.6/1.7 4.04/4.044/4.08/4.18,1.55/1.56/1.6/1.7 4/3.996/4/4.02,1.45/1.44/1.4/1.3 g
bar site contour-6-w D@lawn 50-500 -11 -4.5 5.98/5.976/5.96/5.92,6.45/6.44/6.4/6.3 6.02/6.024/6.04/6.08,6.55/6.56/6.6/6.7 6.04/6.044/6.08/6.18,6.55/6.56/6.6/6.7 6/5.996/6/6.02,6.45/6.44/6.4/6.3 g
bar site contour-6-e D@lawn 50-500 4.5 7 5.98/5.976/5.96/5.92,6.45/6.44/6.4/6.3 6.02/6.024/6.04/6.08,6.55/6.56/6.6/6.7 6.04/6.044/6.08/6.18,6.55/6.56/6.6/6.7 6/5.996/6/6.02,6.45/6.44/6.4/6.3 g
bar site contour-6-ee D@lawn 50-500 8.2 11 5.98/5.976/5.96/5.92,6.45/6.44/6.4/6.3 6.02/6.024/6.04/6.08,6.55/6.56/6.6/6.7 6.04/6.044/6.08/6.18,6.55/6.56/6.6/6.7 6/5.996/6/6.02,6.45/6.44/6.4/6.3 g
bar site contour-8-w D@lawn 50-200 -11 -4.5 7.98/7.976/7.96/7.92,11.45/11.44/11.4/11.3 8.02/8.024/8.04/8.08,11.55/11.56/11.6/11.7 8.04/8.044/8.08/8.18,11.55/11.56/11.6/11.7 8/7.996/8/8.02,11.45/11.44/11.4/11.3 g
bar site contour-8-e D@lawn 50-200 4.5 7 7.98/7.976/7.96/7.92,11.45/11.44/11.4/11.3 8.02/8.024/8.04/8.08,11.55/11.56/11.6/11.7 8.04/8.044/8.08/8.18,11.55/11.56/11.6/11.7 8/7.996/8/8.02,11.45/11.44/11.4/11.3 g
bar site contour-8-ee D@lawn 50-200 8.2 11 7.98/7.976/7.96/7.92,11.45/11.44/11.4/11.3 8.02/8.024/8.04/8.08,11.55/11.56/11.6/11.7 8.04/8.044/8.08/8.18,11.55/11.56/11.6/11.7 8/7.996/8/8.02,11.45/11.44/11.4/11.3 g
bar site contour-10-all D@lawn 50-500 -11 11 9.98/9.976/9.96/9.92,16.45/16.44/16.4/16.3 10.02/10.024/10.04/10.08,16.55/16.56/16.6/16.7 10.04/10.044/10.08/10.18,16.55/16.56/16.6/16.7 10/9.996/10/10.02,16.45/16.44/16.4/16.3 g
bar site lawn-w V@lawn 50-500 -11 -4.5 -G,-14.5 -G,-8.5 10.24-G,17.1 10.24,17.1 0,-8.5 0,-14.5 g
bar site lawn-e V@lawn 50-500 4.5 11 -G,-14.5 -G,-8.5 10.24-G,17.1 10.24,17.1 0,-8.5 0,-14.5 g
box site apron L@paving 50-500 -4.5 4.5 -G 0 -14.5 -8.5 g
box site front-lawn V@lawn 50-100 -.15 1.8 0 .03 -14.5 -8.5 g
box site front-path L@paving 50-100 4.5 8.2 0 .03 -9.8 -8.5 g
bar site veranda-gravel H@gravel 50-500 -4.5 4.5 7-G,9 9.04-G,14.1 9.04,14.1 7,9 g
bar site garden-lawn V@lawn 50-500 -4.5 4.5 9.04-G,14.1 10.24-G,17.1 10.24,17.1 9.04,14.1 g
bar site garden-stair L@paving 50 7 8.2 0,-8.5 2.109,-4.1 2.26,-4.1 2.26,-2.9 4.369,1.5 4.52,1.5 4.52,2.7 6.629,7.1 6.78,7.1 6.78,8.3 8.889,12.7 9.04,12.7 9.04,14.1 8.4,14.1 -.6,-8.5 g
bar site step-1-01 L@paving 50 7 8.2 0,-8.5 .151,-8.5 .151,-8.186 g
bar site step-1-02 O@paving 50 7 8.2 .151,-8.186 .301,-8.186 .301,-7.871 g
bar site step-1-03 L@paving 50 7 8.2 .301,-7.871 .452,-7.871 .452,-7.557 g
bar site step-1-04 O@paving 50 7 8.2 .452,-7.557 .603,-7.557 .603,-7.243 g
bar site step-1-05 L@paving 50 7 8.2 .603,-7.243 .753,-7.243 .753,-6.929 g
bar site step-1-06 O@paving 50 7 8.2 .753,-6.929 .904,-6.929 .904,-6.614 g
bar site step-1-07 L@paving 50 7 8.2 .904,-6.614 1.055,-6.614 1.055,-6.3 g
bar site step-1-08 O@paving 50 7 8.2 1.055,-6.3 1.205,-6.3 1.205,-5.986 g
bar site step-1-09 L@paving 50 7 8.2 1.205,-5.986 1.356,-5.986 1.356,-5.671 g
bar site step-1-10 O@paving 50 7 8.2 1.356,-5.671 1.507,-5.671 1.507,-5.357 g
bar site step-1-11 L@paving 50 7 8.2 1.507,-5.357 1.657,-5.357 1.657,-5.043 g
bar site step-1-12 O@paving 50 7 8.2 1.657,-5.043 1.808,-5.043 1.808,-4.729 g
bar site step-1-13 L@paving 50 7 8.2 1.808,-4.729 1.959,-4.729 1.959,-4.414 g
bar site step-1-14 O@paving 50 7 8.2 1.959,-4.414 2.109,-4.414 2.109,-4.1 g
bar site step-2-01 L@paving 50 7 8.2 2.26,-2.9 2.411,-2.9 2.411,-2.586 g
bar site step-2-02 O@paving 50 7 8.2 2.411,-2.586 2.561,-2.586 2.561,-2.271 g
bar site step-2-03 L@paving 50 7 8.2 2.561,-2.271 2.712,-2.271 2.712,-1.957 g
bar site step-2-04 O@paving 50 7 8.2 2.712,-1.957 2.863,-1.957 2.863,-1.643 g
bar site step-2-05 L@paving 50 7 8.2 2.863,-1.643 3.013,-1.643 3.013,-1.329 g
bar site step-2-06 O@paving 50 7 8.2 3.013,-1.329 3.164,-1.329 3.164,-1.014 g
bar site step-2-07 L@paving 50 7 8.2 3.164,-1.014 3.315,-1.014 3.315,-.7 g
bar site step-2-08 O@paving 50 7 8.2 3.315,-.7 3.465,-.7 3.465,-.386 g
bar site step-2-09 L@paving 50 7 8.2 3.465,-.386 3.616,-.386 3.616,-.071 g
bar site step-2-10 O@paving 50 7 8.2 3.616,-.071 3.767,-.071 3.767,.243 g
bar site step-2-11 L@paving 50 7 8.2 3.767,.243 3.917,.243 3.917,.557 g
bar site step-2-12 O@paving 50 7 8.2 3.917,.557 4.068,.557 4.068,.871 g
bar site step-2-13 L@paving 50 7 8.2 4.068,.871 4.219,.871 4.219,1.186 g
bar site step-2-14 O@paving 50 7 8.2 4.219,1.186 4.369,1.186 4.369,1.5 g
bar site step-3-01 L@paving 50 7 8.2 4.52,2.7 4.671,2.7 4.671,3.014 g
bar site step-3-02 O@paving 50 7 8.2 4.671,3.014 4.821,3.014 4.821,3.329 g
bar site step-3-03 L@paving 50 7 8.2 4.821,3.329 4.972,3.329 4.972,3.643 g
bar site step-3-04 O@paving 50 7 8.2 4.972,3.643 5.123,3.643 5.123,3.957 g
bar site step-3-05 L@paving 50 7 8.2 5.123,3.957 5.273,3.957 5.273,4.271 g
bar site step-3-06 O@paving 50 7 8.2 5.273,4.271 5.424,4.271 5.424,4.586 g
bar site step-3-07 L@paving 50 7 8.2 5.424,4.586 5.575,4.586 5.575,4.9 g
bar site step-3-08 O@paving 50 7 8.2 5.575,4.9 5.725,4.9 5.725,5.214 g
bar site step-3-09 L@paving 50 7 8.2 5.725,5.214 5.876,5.214 5.876,5.529 g
bar site step-3-10 O@paving 50 7 8.2 5.876,5.529 6.027,5.529 6.027,5.843 g
bar site step-3-11 L@paving 50 7 8.2 6.027,5.843 6.177,5.843 6.177,6.157 g
bar site step-3-12 O@paving 50 7 8.2 6.177,6.157 6.328,6.157 6.328,6.471 g
bar site step-3-13 L@paving 50 7 8.2 6.328,6.471 6.479,6.471 6.479,6.786 g
bar site step-3-14 O@paving 50 7 8.2 6.479,6.786 6.629,6.786 6.629,7.1 g
bar site step-4-01 L@paving 50 7 8.2 6.78,8.3 6.931,8.3 6.931,8.614 g
bar site step-4-02 O@paving 50 7 8.2 6.931,8.614 7.081,8.614 7.081,8.929 g
bar site step-4-03 L@paving 50 7 8.2 7.081,8.929 7.232,8.929 7.232,9.243 g
bar site step-4-04 O@paving 50 7 8.2 7.232,9.243 7.383,9.243 7.383,9.557 g
bar site step-4-05 L@paving 50 7 8.2 7.383,9.557 7.533,9.557 7.533,9.871 g
bar site step-4-06 O@paving 50 7 8.2 7.533,9.871 7.684,9.871 7.684,10.186 g
bar site step-4-07 L@paving 50 7 8.2 7.684,10.186 7.835,10.186 7.835,10.5 g
bar site step-4-08 O@paving 50 7 8.2 7.835,10.5 7.985,10.5 7.985,10.814 g
bar site step-4-09 L@paving 50 7 8.2 7.985,10.814 8.136,10.814 8.136,11.129 g
bar site step-4-10 O@paving 50 7 8.2 8.136,11.129 8.287,11.129 8.287,11.443 g
bar site step-4-11 L@paving 50 7 8.2 8.287,11.443 8.437,11.443 8.437,11.757 g
bar site step-4-12 O@paving 50 7 8.2 8.437,11.757 8.588,11.757 8.588,12.071 g
bar site step-4-13 L@paving 50 7 8.2 8.588,12.071 8.739,12.071 8.739,12.386 g
bar site step-4-14 O@paving 50 7 8.2 8.739,12.386 8.889,12.386 8.889,12.7 g
bar site garden-stair L@paving 100 7 8.2 0,-8.5 1.977,-4.1 2.26,-4.1 2.26,-2.9 4.237,1.5 4.52,1.5 4.52,2.7 6.497,7.1 6.78,7.1 6.78,8.3 8.758,12.7 9.04,12.7 9.04,14.1 8.4,14.1 -.6,-8.5 g
bar site step-1-01 O@paving 100 7 8.2 0,-8.5 .282,-8.5 .282,-7.871 g
bar site step-1-02 L@paving 100 7 8.2 .282,-7.871 .565,-7.871 .565,-7.243 g
bar site step-1-03 O@paving 100 7 8.2 .565,-7.243 .847,-7.243 .847,-6.614 g
bar site step-1-04 L@paving 100 7 8.2 .847,-6.614 1.13,-6.614 1.13,-5.986 g
bar site step-1-05 O@paving 100 7 8.2 1.13,-5.986 1.412,-5.986 1.412,-5.357 g
bar site step-1-06 L@paving 100 7 8.2 1.412,-5.357 1.695,-5.357 1.695,-4.729 g
bar site step-1-07 O@paving 100 7 8.2 1.695,-4.729 1.977,-4.729 1.977,-4.1 g
bar site step-2-01 O@paving 100 7 8.2 2.26,-2.9 2.542,-2.9 2.542,-2.271 g
bar site step-2-02 L@paving 100 7 8.2 2.542,-2.271 2.825,-2.271 2.825,-1.643 g
bar site step-2-03 O@paving 100 7 8.2 2.825,-1.643 3.107,-1.643 3.107,-1.014 g
bar site step-2-04 L@paving 100 7 8.2 3.107,-1.014 3.39,-1.014 3.39,-.386 g
bar site step-2-05 O@paving 100 7 8.2 3.39,-.386 3.672,-.386 3.672,.243 g
bar site step-2-06 L@paving 100 7 8.2 3.672,.243 3.955,.243 3.955,.871 g
bar site step-2-07 O@paving 100 7 8.2 3.955,.871 4.237,.871 4.237,1.5 g
bar site step-3-01 O@paving 100 7 8.2 4.52,2.7 4.802,2.7 4.802,3.329 g
bar site step-3-02 L@paving 100 7 8.2 4.802,3.329 5.085,3.329 5.085,3.957 g
bar site step-3-03 O@paving 100 7 8.2 5.085,3.957 5.367,3.957 5.367,4.586 g
bar site step-3-04 L@paving 100 7 8.2 5.367,4.586 5.65,4.586 5.65,5.214 g
bar site step-3-05 O@paving 100 7 8.2 5.65,5.214 5.932,5.214 5.932,5.843 g
bar site step-3-06 L@paving 100 7 8.2 5.932,5.843 6.215,5.843 6.215,6.471 g
bar site step-3-07 O@paving 100 7 8.2 6.215,6.471 6.497,6.471 6.497,7.1 g
bar site step-4-01 O@paving 100 7 8.2 6.78,8.3 7.062,8.3 7.062,8.929 g
bar site step-4-02 L@paving 100 7 8.2 7.062,8.929 7.345,8.929 7.345,9.557 g
bar site step-4-03 O@paving 100 7 8.2 7.345,9.557 7.628,9.557 7.628,10.186 g
bar site step-4-04 L@paving 100 7 8.2 7.628,10.186 7.91,10.186 7.91,10.814 g
bar site step-4-05 O@paving 100 7 8.2 7.91,10.814 8.193,10.814 8.193,11.443 g
bar site step-4-06 L@paving 100 7 8.2 8.193,11.443 8.475,11.443 8.475,12.071 g
bar site step-4-07 O@paving 100 7 8.2 8.475,12.071 8.758,12.071 8.758,12.7 g
bar site garden-stair L@paving 200 7 8.2 0,-8.5 2.26,-4.1 2.26,-2.9 4.52,1.5 4.52,2.7 6.78,7.1 6.78,8.3 9.04,12.7 9.04,14.1 8.4,14.1 -.6,-8.5 g
bar site step-1-01 L@paving 200 7 8.2 0,-8.5 .565,-8.5 .565,-7.4 g
bar site step-1-02 O@paving 200 7 8.2 .565,-7.4 1.13,-7.4 1.13,-6.3 g
bar site step-1-03 L@paving 200 7 8.2 1.13,-6.3 1.695,-6.3 1.695,-5.2 g
bar site step-1-04 O@paving 200 7 8.2 1.695,-5.2 2.26,-5.2 2.26,-4.1 g
bar site step-2-01 L@paving 200 7 8.2 2.26,-2.9 2.825,-2.9 2.825,-1.8 g
bar site step-2-02 O@paving 200 7 8.2 2.825,-1.8 3.39,-1.8 3.39,-.7 g
bar site step-2-03 L@paving 200 7 8.2 3.39,-.7 3.955,-.7 3.955,.4 g
bar site step-2-04 O@paving 200 7 8.2 3.955,.4 4.52,.4 4.52,1.5 g
bar site step-3-01 L@paving 200 7 8.2 4.52,2.7 5.085,2.7 5.085,3.8 g
bar site step-3-02 O@paving 200 7 8.2 5.085,3.8 5.65,3.8 5.65,4.9 g
bar site step-3-03 L@paving 200 7 8.2 5.65,4.9 6.215,4.9 6.215,6 g
bar site step-3-04 O@paving 200 7 8.2 6.215,6 6.78,6 6.78,7.1 g
bar site step-4-01 L@paving 200 7 8.2 6.78,8.3 7.345,8.3 7.345,9.4 g
bar site step-4-02 O@paving 200 7 8.2 7.345,9.4 7.91,9.4 7.91,10.5 g
bar site step-4-03 L@paving 200 7 8.2 7.91,10.5 8.475,10.5 8.475,11.6 g
bar site step-4-04 O@paving 200 7 8.2 8.475,11.6 9.04,11.6 9.04,12.7 g
bar site garden-stair L@paving 500 7 8.2 0,-8.5 2.26,-4.1 2.26,-2.9 4.52,1.5 4.52,2.7 6.78,7.1 6.78,8.3 9.04,12.7 9.04,14.1 8.4,14.1 -.6,-8.5 g
bar site step-1-01 L@paving 500 7 8.2 0,-8.5 1.13,-8.5 1.13,-6.3 g
bar site step-1-02 O@paving 500 7 8.2 1.13,-6.3 2.26,-6.3 2.26,-4.1 g
bar site step-2-01 L@paving 500 7 8.2 2.26,-2.9 3.39,-2.9 3.39,-.7 g
bar site step-2-02 O@paving 500 7 8.2 3.39,-.7 4.52,-.7 4.52,1.5 g
bar site step-3-01 L@paving 500 7 8.2 4.52,2.7 5.65,2.7 5.65,4.9 g
bar site step-3-02 O@paving 500 7 8.2 5.65,4.9 6.78,4.9 6.78,7.1 g
bar site step-4-01 L@paving 500 7 8.2 6.78,8.3 7.91,8.3 7.91,10.5 g
bar site step-4-02 O@paving 500 7 8.2 7.91,10.5 9.04,10.5 9.04,12.7 g
bar site rail-in-1 D@steel 50 7.06 7.06+r+r .9,-8.5 3.16,-4.1 3.21,-4.1 .95,-8.5
box site rail-in-1-level D@steel 50 7.06 7.06+r+r 3.16 3.21 -4.1 -2.9
box site post-in-1-1 D@steel 50 7.06 7.06+r+r .151 .981 -8.368 -8.318
box site post-in-1-2 D@steel 50 7.06 7.06+r+r .904 1.788 -6.796 -6.746
box site post-in-1-3 D@steel 50 7.06 7.06+r+r 1.657 2.595 -5.225 -5.175
box site post-in-1-top D@steel 50 7.06 7.06+r+r 2.26 3.16 -4.075 -4.025
bar site rail-in-2 D@steel 50 7.06 7.06+r+r 3.16,-2.9 5.42,1.5 5.47,1.5 3.21,-2.9
box site rail-in-2-level D@steel 50 7.06 7.06+r+r 5.42 5.47 1.5 2.7
box site post-in-2-1 D@steel 50 7.06 7.06+r+r 2.411 3.241 -2.768 -2.718
box site post-in-2-2 D@steel 50 7.06 7.06+r+r 3.164 4.048 -1.196 -1.146
box site post-in-2-3 D@steel 50 7.06 7.06+r+r 3.917 4.855 .375 .425
box site post-in-2-top D@steel 50 7.06 7.06+r+r 4.52 5.42 1.525 1.575
bar site rail-in-3 D@steel 50 7.06 7.06+r+r 5.42,2.7 7.68,7.1 7.73,7.1 5.47,2.7
box site rail-in-3-level D@steel 50 7.06 7.06+r+r 7.68 7.73 7.1 8.3
box site post-in-3-1 D@steel 50 7.06 7.06+r+r 4.671 5.501 2.832 2.882
box site post-in-3-2 D@steel 50 7.06 7.06+r+r 5.424 6.308 4.404 4.454
box site post-in-3-3 D@steel 50 7.06 7.06+r+r 6.177 7.115 5.975 6.025
box site post-in-3-top D@steel 50 7.06 7.06+r+r 6.78 7.68 7.125 7.175
bar site rail-in-4 D@steel 50 7.06 7.06+r+r 7.68,8.3 9.94,12.7 9.99,12.7 7.73,8.3
box site post-in-4-1 D@steel 50 7.06 7.06+r+r 6.931 7.761 8.432 8.482
box site post-in-4-2 D@steel 50 7.06 7.06+r+r 7.684 8.568 10.004 10.054
box site post-in-4-3 D@steel 50 7.06 7.06+r+r 8.437 9.375 11.575 11.625
box site post-in-4-top D@steel 50 7.06 7.06+r+r 9.04 9.94 12.725 12.775
bar site rail-out-1 D@steel 50 8.16-r-r 8.16 .9,-8.5 3.16,-4.1 3.21,-4.1 .95,-8.5
box site rail-out-1-level D@steel 50 8.16-r-r 8.16 3.16 3.21 -4.1 -2.9
box site post-out-1-1 D@steel 50 8.16-r-r 8.16 .151 .981 -8.368 -8.318
box site post-out-1-2 D@steel 50 8.16-r-r 8.16 .904 1.788 -6.796 -6.746
box site post-out-1-3 D@steel 50 8.16-r-r 8.16 1.657 2.595 -5.225 -5.175
box site post-out-1-top D@steel 50 8.16-r-r 8.16 2.26 3.16 -4.075 -4.025
bar site rail-out-2 D@steel 50 8.16-r-r 8.16 3.16,-2.9 5.42,1.5 5.47,1.5 3.21,-2.9
box site rail-out-2-level D@steel 50 8.16-r-r 8.16 5.42 5.47 1.5 2.7
box site post-out-2-1 D@steel 50 8.16-r-r 8.16 2.411 3.241 -2.768 -2.718
box site post-out-2-2 D@steel 50 8.16-r-r 8.16 3.164 4.048 -1.196 -1.146
box site post-out-2-3 D@steel 50 8.16-r-r 8.16 3.917 4.855 .375 .425
box site post-out-2-top D@steel 50 8.16-r-r 8.16 4.52 5.42 1.525 1.575
bar site rail-out-3 D@steel 50 8.16-r-r 8.16 5.42,2.7 7.68,7.1 7.73,7.1 5.47,2.7
box site rail-out-3-level D@steel 50 8.16-r-r 8.16 7.68 7.73 7.1 8.3
box site post-out-3-1 D@steel 50 8.16-r-r 8.16 4.671 5.501 2.832 2.882
box site post-out-3-2 D@steel 50 8.16-r-r 8.16 5.424 6.308 4.404 4.454
box site post-out-3-3 D@steel 50 8.16-r-r 8.16 6.177 7.115 5.975 6.025
box site post-out-3-top D@steel 50 8.16-r-r 8.16 6.78 7.68 7.125 7.175
bar site rail-out-4 D@steel 50 8.16-r-r 8.16 7.68,8.3 9.94,12.7 9.99,12.7 7.73,8.3
box site rail-out-4-level D@steel 50 8.16-r-r 8.16 9.94 9.99 12.7 14.1
box site post-out-4-1 D@steel 50 8.16-r-r 8.16 6.931 7.761 8.432 8.482
box site post-out-4-2 D@steel 50 8.16-r-r 8.16 7.684 8.568 10.004 10.054
box site post-out-4-3 D@steel 50 8.16-r-r 8.16 8.437 9.375 11.575 11.625
box site post-out-4-top D@steel 50 8.16-r-r 8.16 9.04 9.94 12.725 12.775
box site post-out-end D@steel 50 8.16-r-r 8.16 9.04 9.94 14.05 14.1
bar site rail-in-1 D@steel 100 7.06 7.06+r+r .9,-8.5 3.16,-4.1 3.22,-4.1 .96,-8.5
box site rail-in-1-level D@steel 100 7.06 7.06+r+r 3.16 3.22 -4.1 -2.9
box site post-in-1-1 D@steel 100 7.06 7.06+r+r .282 1.061 -8.216 -8.156
box site post-in-1-2 D@steel 100 7.06 7.06+r+r 1.13 2.03 -6.33 -6.27
box site post-in-1-top D@steel 100 7.06 7.06+r+r 2.26 3.16 -4.07 -4.01
bar site rail-in-2 D@steel 100 7.06 7.06+r+r 3.16,-2.9 5.42,1.5 5.48,1.5 3.22,-2.9
box site rail-in-2-level D@steel 100 7.06 7.06+r+r 5.42 5.48 1.5 2.7
box site post-in-2-1 D@steel 100 7.06 7.06+r+r 2.542 3.321 -2.616 -2.556
box site post-in-2-2 D@steel 100 7.06 7.06+r+r 3.39 4.29 -.73 -.67
box site post-in-2-top D@steel 100 7.06 7.06+r+r 4.52 5.42 1.53 1.59
bar site rail-in-3 D@steel 100 7.06 7.06+r+r 5.42,2.7 7.68,7.1 7.74,7.1 5.48,2.7
box site rail-in-3-level D@steel 100 7.06 7.06+r+r 7.68 7.74 7.1 8.3
box site post-in-3-1 D@steel 100 7.06 7.06+r+r 4.802 5.581 2.984 3.044
box site post-in-3-2 D@steel 100 7.06 7.06+r+r 5.65 6.55 4.87 4.93
box site post-in-3-top D@steel 100 7.06 7.06+r+r 6.78 7.68 7.13 7.19
bar site rail-in-4 D@steel 100 7.06 7.06+r+r 7.68,8.3 9.94,12.7 10,12.7 7.74,8.3
box site post-in-4-1 D@steel 100 7.06 7.06+r+r 7.062 7.841 8.584 8.644
box site post-in-4-2 D@steel 100 7.06 7.06+r+r 7.91 8.81 10.47 10.53
box site post-in-4-top D@steel 100 7.06 7.06+r+r 9.04 9.94 12.73 12.79
bar site rail-out-1 D@steel 100 8.16-r-r 8.16 .9,-8.5 3.16,-4.1 3.22,-4.1 .96,-8.5
box site rail-out-1-level D@steel 100 8.16-r-r 8.16 3.16 3.22 -4.1 -2.9
box site post-out-1-1 D@steel 100 8.16-r-r 8.16 .282 1.061 -8.216 -8.156
box site post-out-1-2 D@steel 100 8.16-r-r 8.16 1.13 2.03 -6.33 -6.27
box site post-out-1-top D@steel 100 8.16-r-r 8.16 2.26 3.16 -4.07 -4.01
bar site rail-out-2 D@steel 100 8.16-r-r 8.16 3.16,-2.9 5.42,1.5 5.48,1.5 3.22,-2.9
box site rail-out-2-level D@steel 100 8.16-r-r 8.16 5.42 5.48 1.5 2.7
box site post-out-2-1 D@steel 100 8.16-r-r 8.16 2.542 3.321 -2.616 -2.556
box site post-out-2-2 D@steel 100 8.16-r-r 8.16 3.39 4.29 -.73 -.67
box site post-out-2-top D@steel 100 8.16-r-r 8.16 4.52 5.42 1.53 1.59
bar site rail-out-3 D@steel 100 8.16-r-r 8.16 5.42,2.7 7.68,7.1 7.74,7.1 5.48,2.7
box site rail-out-3-level D@steel 100 8.16-r-r 8.16 7.68 7.74 7.1 8.3
box site post-out-3-1 D@steel 100 8.16-r-r 8.16 4.802 5.581 2.984 3.044
box site post-out-3-2 D@steel 100 8.16-r-r 8.16 5.65 6.55 4.87 4.93
box site post-out-3-top D@steel 100 8.16-r-r 8.16 6.78 7.68 7.13 7.19
bar site rail-out-4 D@steel 100 8.16-r-r 8.16 7.68,8.3 9.94,12.7 10,12.7 7.74,8.3
box site rail-out-4-level D@steel 100 8.16-r-r 8.16 9.94 10 12.7 14.1
box site post-out-4-1 D@steel 100 8.16-r-r 8.16 7.062 7.841 8.584 8.644
box site post-out-4-2 D@steel 100 8.16-r-r 8.16 7.91 8.81 10.47 10.53
box site post-out-4-top D@steel 100 8.16-r-r 8.16 9.04 9.94 12.73 12.79
box site post-out-end D@steel 100 8.16-r-r 8.16 9.04 9.94 14.04 14.1
bar site rail-in-1 D@steel 200 7.06 7.06+r+r .9,-8.5 3.16,-4.1 3.26,-4.1 1,-8.5 g
box site rail-in-1-level D@steel 200 7.06 7.06+r+r 3.16 3.26 -4.1 -2.9 g
box site post-in-1-1 D@steel 200 7.06 7.06+r+r .565 1.182 -8 -7.9 g
box site post-in-1-top D@steel 200 7.06 7.06+r+r 2.26 3.16 -4.05 -3.95 g
bar site rail-in-2 D@steel 200 7.06 7.06+r+r 3.16,-2.9 5.42,1.5 5.52,1.5 3.26,-2.9 g
box site rail-in-2-level D@steel 200 7.06 7.06+r+r 5.42 5.52 1.5 2.7 g
box site post-in-2-1 D@steel 200 7.06 7.06+r+r 2.825 3.442 -2.4 -2.3 g
box site post-in-2-top D@steel 200 7.06 7.06+r+r 4.52 5.42 1.55 1.65 g
bar site rail-in-3 D@steel 200 7.06 7.06+r+r 5.42,2.7 7.68,7.1 7.78,7.1 5.52,2.7 g
box site rail-in-3-level D@steel 200 7.06 7.06+r+r 7.68 7.78 7.1 8.3 g
box site post-in-3-1 D@steel 200 7.06 7.06+r+r 5.085 5.702 3.2 3.3 g
box site post-in-3-top D@steel 200 7.06 7.06+r+r 6.78 7.68 7.15 7.25 g
bar site rail-in-4 D@steel 200 7.06 7.06+r+r 7.68,8.3 9.94,12.7 10.04,12.7 7.78,8.3 g
box site post-in-4-1 D@steel 200 7.06 7.06+r+r 7.345 7.963 8.8 8.9 g
box site post-in-4-top D@steel 200 7.06 7.06+r+r 9.04 9.94 12.75 12.85 g
bar site rail-out-1 D@steel 200 8.16-r-r 8.16 .9,-8.5 3.16,-4.1 3.26,-4.1 1,-8.5 g
box site rail-out-1-level D@steel 200 8.16-r-r 8.16 3.16 3.26 -4.1 -2.9 g
box site post-out-1-1 D@steel 200 8.16-r-r 8.16 .565 1.182 -8 -7.9 g
box site post-out-1-top D@steel 200 8.16-r-r 8.16 2.26 3.16 -4.05 -3.95 g
bar site rail-out-2 D@steel 200 8.16-r-r 8.16 3.16,-2.9 5.42,1.5 5.52,1.5 3.26,-2.9 g
box site rail-out-2-level D@steel 200 8.16-r-r 8.16 5.42 5.52 1.5 2.7 g
box site post-out-2-1 D@steel 200 8.16-r-r 8.16 2.825 3.442 -2.4 -2.3 g
box site post-out-2-top D@steel 200 8.16-r-r 8.16 4.52 5.42 1.55 1.65 g
bar site rail-out-3 D@steel 200 8.16-r-r 8.16 5.42,2.7 7.68,7.1 7.78,7.1 5.52,2.7 g
box site rail-out-3-level D@steel 200 8.16-r-r 8.16 7.68 7.78 7.1 8.3 g
box site post-out-3-1 D@steel 200 8.16-r-r 8.16 5.085 5.702 3.2 3.3 g
box site post-out-3-top D@steel 200 8.16-r-r 8.16 6.78 7.68 7.15 7.25 g
bar site rail-out-4 D@steel 200 8.16-r-r 8.16 7.68,8.3 9.94,12.7 10.04,12.7 7.78,8.3 g
box site rail-out-4-level D@steel 200 8.16-r-r 8.16 9.94 10.04 12.7 14.1 g
box site post-out-4-1 D@steel 200 8.16-r-r 8.16 7.345 7.963 8.8 8.9 g
box site post-out-4-top D@steel 200 8.16-r-r 8.16 9.04 9.94 12.75 12.85 g
box site post-out-end D@steel 200 8.16-r-r 8.16 9.04 9.94 14 14.1 g
bar site retaining-w L@concrete 50-500 -4.5 -4.1 -G,-8.5 .2,-8.5 2.58,-2.5 2.58,.5 -G,.5
bar site retaining-e L@concrete 50-500 4.1 4.5 -G,-8.5 .2,-8.5 2.58,-2.5 2.58,.5 -G,.5
box site garden-landing L@paving 50-500 4.5 7 8.6 9.04 12.7 14.1 g
bar site retaining-guard-w O@safety-glass 50-200 -4.1-t-t -4.1 .2,-8.5 2.58,-2.5 3.63,-2.5 1.25,-8.5
bar site retaining-guard-e O@safety-glass 50-200 4.1 4.1+t+t .2,-8.5 2.58,-2.5 3.63,-2.5 1.25,-8.5
box house pod-seat O@fabric 50-100 -2.2 -1.4 9.1 9.52 -11 -10.35 n=2,x,3.6
box house pod-back D@fabric 50-100 -2.2 -1.4 9.1 10.6 -10.35 -10.2 e 0 0 .15 .15 n=2,x,3.6
box house pod D@fabric 200-500 -2.2/-2.2/-2.2/-2.3 -1.4/-1.4/-1.4/-1.3 9.1 10.6/10.6/10.6/10.5 -10.8 -10.2 e 0 0 .15/.15/.15/.25 .15/.15/.15/.25 n=2,x,3.6
box house court V@sports-floor 50-500 -4.1 4.1 12.2 12.25 -11.3 5.1 r=body
ribp house court-ring-sw G@line-paint 50-500 12.25 12.25+K W -3.03,3.68+W*.5 -3.03,-9.68 3.03+W*.5,-9.68
ribp house court-ring-ne G@line-paint 50-500 12.25 12.25+K W -3.03-W*.5,3.68 3.03,3.68 3.03,-9.68-W*.5
box house court-single-w G@line-paint 50-100 -2.61-W*.5 -2.61+W*.5 12.25 12.25+K -9.65 3.65
box house court-single-e G@line-paint 50-100 2.61-W*.5 2.61+W*.5 12.25 12.25+K -9.65 3.65
box house court-short-s G@line-paint 50-500 -3 3 12.25 12.25+K -4.98-W*.5 -4.98+W*.5
box house court-short-n G@line-paint 50-500 -3 3 12.25 12.25+K -1.02-W*.5 -1.02+W*.5
box house court-long-s G@line-paint 50 -3 3 12.25 12.25+K -8.96 -8.88
box house court-long-n G@line-paint 50 -3 3 12.25 12.25+K 2.88 2.96
box house court-centre-s G@line-paint 50-500 -W*.5 W*.5 12.25 12.25+K -9.65 -5
box house court-centre-n G@line-paint 50-500 -W*.5 W*.5 12.25 12.25+K -1 3.65
box house net-post-w D@steel 50-500 -3.12/-3.15/-3.2/-3.35 -3.05 12.25 13.8 -3.035/-3.05/-3.07/-3.15 -2.965/-2.95/-2.93/-2.85
box house net-post-e D@steel 50-500 3.05 3.12/3.15/3.2/3.35 12.25 13.8 -3.035/-3.05/-3.07/-3.15 -2.965/-2.95/-2.93/-2.85
box house net-cord D@net 50-200 -3.05 3.05 13.04 13.07/13.08/13.11 -3-t -3+t
box house net-mid-1 D@net 50-100 -3.05 3.05 13.27/13.36 13.3/13.4 -3-t -3+t
box house net-mid-2 D@net 50 -3.05 3.05 13.5 13.53 -3-t -3+t
box house net-strand D@net 50 -2.265 -2.235 13.07 13.72 -3-t -3+t n=7,x,.75
box house net-strand D@net 100 -2.02 -1.98 13.08 13.7 -3-t -3+t n=5,x,1
box house net-strand D@net 200 -1.535 -1.465 13.11 13.66 -3-t -3+t n=3,x,1.5
box house roof-pavers L@paving 50-500 -4.1 4.1 12.2 12.25 5.1 8.6
box house lift-overrun H@skin 50-200 -.08 1.9 12.25 12.85 5.26/5.26/5.3/5.3 7.31 p .15
box house heat-pump D@unit 50-200 -4 -2.9 12.25 13.15 8 8.45 e .1
box house heat-pump-fan C@unit 50 -3.7 -3.2 12.45 12.95 8-K 8 e .15
box house veranda H@larch 50-500 -4.5 4.5 8.84 9.04 9 14.1
box house veranda-board L@larch 50 -4.5 4.5 9.04 9.04+K 9.15 9.45 n=8,z,.6
box house veranda-board L@larch 100 -4.5 4.5 9.04 9.04+K 9.3 9.9 n=4,z,1.2
box house veranda-board L@larch 200 -4.5 4.5 9.04 9.04+K 9.45 10.25 n=3,z,1.7
box house veranda-board L@larch 500 -4.5 4.5 9.04 9.04+K 9.7 10.9 n=2,z,2.6
box house veranda-beam L@larch 50 -4.5 4.5 8.65 8.84 10.62 10.78 n=2,z,1.7
box house veranda-beam L@larch 100 -4.5 4.5 8.62 8.84 10.6 10.8
box house veranda-post-a O@larch 50 -4.455 -4.305 7.6 8.65 10.62 10.78 n=5,x,2.19
box house veranda-post-b O@larch 50 -4.455 -4.305 8.3 8.65 12.32 12.48 n=5,x,2.19
box house veranda-post O@larch 100 -4.5 -4.3 7.6 8.62 10.6 10.8 n=3,x,4.4
box house veranda-post O@larch 200 -4.5 -4.2 7.6 8.84 10.55 10.85 n=3,x,4.35
box house veranda-post O@larch 500 -4.5 -4 7.55 8.84 10.45 10.95 n=3,x,4.25
box house table-top O@fitout 50-100 -3.2 -1.2 9.72/9.7 9.78 11.1 12 p .06
box house table-leg L@fitout 50 -3.1 -3 9.06 9.72 11.2 11.9 n=2,x,1.8
box house table-foot L@fitout 100 -2.9 -1.5 9.06 9.7 11.3 11.8
box house bench-a O@fitout 50 -3.2 -1.2 9.44 9.5 10.5 10.9
box house bench-b O@fitout 50 -3.2 -1.2 9.44 9.5 12.2 12.6
box house bench-a-leg L@fitout 50 -3.1 -3 9.06 9.44 10.55 10.85 n=2,x,1.8
box house bench-b-leg L@fitout 50 -3.1 -3 9.06 9.44 12.25 12.55 n=2,x,1.8
box house table O@fitout 200 -3.2 -1.2 9.08 9.78 11.1 12
box house bench O@fitout 100-200 -3.2 -1.2 9.06/9.06/9.08 9.5 10.5 10.9 n=2,z,1.7
box house table O@fitout 500 -3.3 -1.1 9.14 9.7 10.4 12.7
box house veranda-light C@larch 50 -4.4 4.4 8.9 8.9+E 14.1 14.1+K
box house veranda-rail-w O@safety-glass 50-200 -4.5 -4.5+t+t 9.04 10.04 9 12.7
box house veranda-rail-e O@safety-glass 50-200 4.5-t-t 4.5 9.04 10.04 9 12.7
bar house court-stair-wall H@steel 50-500 4.5 4.5+r+r 9.04,12.965 12.06,8.22 12.06,7.14 11.8,7.14 11.71,8.22 9.04,12.415
bar house court-stair-free H@steel 50-500 5.6-r-r 5.6 9.04,12.965 12.06,8.22 12.06,7.14 11.8,7.14 11.71,8.22 9.04,12.415
box house court-landing L@steel 50-500 4.5+r+r 5.6-r-r 12.07/11.89/11.61/11.18 12.25 7.14 8.22/8.52/8.52/8.52
bar house court-stair-rail O@safety-glass 50-200 5.6-t-t 5.6 9.21,13.1 12.3,8.22 12.3,7.14 13.25,7.14 13.25,8.22 10.15,13.1
ribf house court-stair-light C@safety-glass 50 5.6-t-t 5.6 E 10.15,13.1 13.25,8.22 13.25,7.14
box house court-tread-01 O@steel 50 4.5+r+r 5.6-r-r 9.04 9.218 12.7 13
box house court-tread-02 L@steel 50 4.5+r+r 5.6-r-r 9.218 9.397 12.42 12.72
box house court-tread-03 O@steel 50 4.5+r+r 5.6-r-r 9.397 9.575 12.14 12.44
box house court-tread-04 L@steel 50 4.5+r+r 5.6-r-r 9.575 9.753 11.86 12.16
box house court-tread-05 O@steel 50 4.5+r+r 5.6-r-r 9.753 9.932 11.58 11.88
box house court-tread-06 L@steel 50 4.5+r+r 5.6-r-r 9.932 10.11 11.3 11.6
box house court-tread-07 O@steel 50 4.5+r+r 5.6-r-r 10.11 10.288 11.02 11.32
box house court-tread-08 L@steel 50 4.5+r+r 5.6-r-r 10.288 10.467 10.74 11.04
box house court-tread-09 O@steel 50 4.5+r+r 5.6-r-r 10.467 10.645 10.46 10.76
box house court-tread-10 L@steel 50 4.5+r+r 5.6-r-r 10.645 10.823 10.18 10.48
box house court-tread-11 O@steel 50 4.5+r+r 5.6-r-r 10.823 11.002 9.9 10.2
box house court-tread-12 L@steel 50 4.5+r+r 5.6-r-r 11.002 11.18 9.62 9.92
box house court-tread-13 O@steel 50 4.5+r+r 5.6-r-r 11.18 11.358 9.34 9.64
box house court-tread-14 L@steel 50 4.5+r+r 5.6-r-r 11.358 11.537 9.06 9.36
box house court-tread-15 O@steel 50 4.5+r+r 5.6-r-r 11.537 11.715 8.78 9.08
box house court-tread-16 L@steel 50 4.5+r+r 5.6-r-r 11.715 11.893 8.5 8.8
box house court-tread-17 O@steel 50 4.5+r+r 5.6-r-r 11.893 12.072 8.22 8.52
box house court-tread-01 O@steel 100 4.5+r+r 5.6-r-r 9.04 9.397 12.44 13
box house court-tread-02 L@steel 100 4.5+r+r 5.6-r-r 9.397 9.753 11.88 12.44
box house court-tread-03 O@steel 100 4.5+r+r 5.6-r-r 9.753 10.11 11.32 11.88
box house court-tread-04 L@steel 100 4.5+r+r 5.6-r-r 10.11 10.467 10.76 11.32
box house court-tread-05 O@steel 100 4.5+r+r 5.6-r-r 10.467 10.823 10.2 10.76
box house court-tread-06 L@steel 100 4.5+r+r 5.6-r-r 10.823 11.18 9.64 10.2
box house court-tread-07 O@steel 100 4.5+r+r 5.6-r-r 11.18 11.537 9.08 9.64
box house court-tread-08 L@steel 100 4.5+r+r 5.6-r-r 11.537 11.893 8.52 9.08
box house court-tread-01 O@steel 200 4.5+r+r 5.6-r-r 9.04 9.682 11.88 13
box house court-tread-02 L@steel 200 4.5+r+r 5.6-r-r 9.682 10.324 10.76 11.88
box house court-tread-03 O@steel 200 4.5+r+r 5.6-r-r 10.324 10.966 9.64 10.76
box house court-tread-04 L@steel 200 4.5+r+r 5.6-r-r 10.966 11.608 8.52 9.64
box house court-tread-01 O@steel 500 4.5+r+r 5.6-r-r 9.04 10.11 10.76 13
box house court-tread-02 L@steel 500 4.5+r+r 5.6-r-r 10.11 11.18 8.52 10.76
box house cellar D@skin 50-500 -4.5 4.5 -.35 2.58 .5 9
box house garage-door L@larch 50-500 -3.85 -.25 .1 2.4 .5-P .5 e .1/.1/.1/.2
box house garage-line D@larch 50-100 -3.8 -.3 .84 .87/.89 .5-P-.02 .5-P n=3/2,y,.46/.7 r=body
box house garage-light C@frame 50-100 -3.85 -.25 2.45 2.45+E .5-P .5
box house entrance-door L@larch 50-200 2.15 3.25 .1 2.4 .5-P .5 e .12
box house entrance-glass C@glass 50-200 3.31 3.97 .1 2.4 .5-P .5 e .08
box house heart-cellar G@concrete 50-500 -3.95 3.95 .05/.05/-.35/-.35 2.5/2.5/2.58/2.58 1.4 8 v=
box house heart-g G@concrete 50-500 -3.72 3.72 3.1 5.54/5.54/5.58/5.58 .35 8 v=
box house heart-u G@concrete 50-500 -3.72 3.72 6.1 8.54/8.54/8.58/8.58 -2.65 8 v=
box house heart-t G@concrete 50-500 -3.72 3.72 9.1 11.7 -8.65 8 v=
box house storey-g D@skin 50-500 -4.1 4.1 2.58 5.58 -.5 8.6
box house storey-u D@skin 50-500 -4.1 4.1 5.58 8.58 -3.5 8.6
box house storey-t D@skin 50-500 -4.1 4.1 8.58 12.2 -9.5 8.6
box house wall-g-w D@skin 50-500 -4.5 -4.1 2.58 5.58 -2.5 9 f 0 0 0 .3
box house wall-g-e D@skin 50-500 4.1 4.5 2.58 5.58 -2.5 9 f 0 0 0 .3
box house wall-u-w D@skin 50-500 -4.5 -4.1 5.58 8.58 -5.5 9 f 0 0 0 .3
box house wall-u-e D@skin 50-500 4.1 4.5 5.58 8.58 -5.5 9 f 0 0 0 .3
box house wall-t-w D@skin 50-500 -4.5 -4.1 8.58 12.6 -11.5 9 f 0 0 0 .3
bar house wall-t-e D@skin 50-500 4.1 4.5 8.88,-11.5 8.58,-11.2 8.58,9 12.6,9 12.6,8.24 12.25,8.24 12.25,7.14 12.6,7.14 12.6,-11.5
bar house floor-g D@skin 50-500 -4.1 4.1 2.88,-2.5 2.58,-2.2 2.58,-.5 3.1,-.5 3.1,-2.5
bar house floor-u D@skin 50-500 -4.1 4.1 5.88,-5.5 5.58,-5.2 5.58,-3.5 6.1,-3.5 6.1,-5.5
bar house floor-t D@skin 50-500 -4.1 4.1 8.88,-11.5 8.58,-11.2 8.58,-9.5 9.1,-9.5 9.1,-11.5
box house head-t D@skin 50-500 -4.1 4.1 11.7 12.2 -11.3 -9.5
box house lintel D@skin 50-500 -4.1 4.1 11.7 12.6 -11.5 -11.3
box house north D@skin 50-500 -4.1 4.1 9 12.6 8.6 9
box house pane-g-1 V@glass 50 -4.05 -2.08 3.15 5.53 -.5-P -.5 e .1
box house pane-g-2 V@glass 50 -2.02 -.1 3.15 5.53 -.5-P -.5 e .1
box house pane-g-3 V@glass 50 .1 2.02 3.15 5.53 -.5-P -.5 e .1
box house pane-g-4 V@glass 50 2.08 4.05 3.15 5.53 -.5-P -.5 e .1
box house pane-g-w V@glass 100 -4.05 -.08 3.15 5.53 -.5-P -.5 e .1
box house pane-g-e V@glass 100 .08 4.05 3.15 5.53 -.5-P -.5 e .1
box house pane-g V@glass 200-500 -4.1 4.1 3.1 5.58 -.5-P -.5
box house pane-u-1 V@glass 50 -4.05 -2.08 6.15 8.53 -3.5-P -3.5 e .1
box house pane-u-2 V@glass 50 -2.02 -.1 6.15 8.53 -3.5-P -3.5 e .1
box house pane-u-3 V@glass 50 .1 2.02 6.15 8.53 -3.5-P -3.5 e .1
box house pane-u-4 V@glass 50 2.08 4.05 6.15 8.53 -3.5-P -3.5 e .1
box house pane-u-w V@glass 100 -4.05 -.08 6.15 8.53 -3.5-P -3.5 e .1
box house pane-u-e V@glass 100 .08 4.05 6.15 8.53 -3.5-P -3.5 e .1
box house pane-u V@glass 200-500 -4.1 4.1 6.1 8.58 -3.5-P -3.5
box house pane-t-1 V@glass 50-200 -4.05 -2.08 9.15 11.65 -9.5-P -9.5 e .1
box house pane-t-3 V@glass 50 .06 2.02 9.15 11.65 -9.5-P -9.5 e .1
box house pane-t-4 V@glass 50 2.08 4.05 9.15 11.65 -9.5-P -9.5 e .1
box house pane-t-e V@glass 100-200 .06 4.05 9.15 11.65 -9.5-P -9.5 e .1
box slide-top pane-t-slide C@glass 50-200 -2.05 0 9.15 11.65 -9.5-P-P -9.5-P e .1
box house pane-t V@glass 500 -4.1 4.1 9.1 11.7 -9.5-P -9.5
box house rail-g O@safety-glass 50-500 -4.1 4.1 3.1 4.2 -2.4 -2.4+t+t
box house rail-u O@safety-glass 50-500 -4.1 4.1 6.1 7.2 -5.4 -5.4+t+t
box house rail-t O@safety-glass 50-500 -4.1 4.1 9.1 10.2 -11.4 -11.4+t+t
box house rail-g-light C@safety-glass 50 -4.1 4.1 4.2 4.2+E -2.4 -2.4+t+t
box house rail-u-light C@safety-glass 50 -4.1 4.1 7.2 7.2+E -5.4 -5.4+t+t
box house rail-t-light C@safety-glass 50 -4.1 4.1 10.2 10.2+E -11.4 -11.4+t+t
box house glow-g C@skin 50-200 -3.8 3.8 2.58-E-E 2.58 -2 .4
box house glow-u C@skin 50-200 -3.8 3.8 5.58-E-E 5.58 -5 -2.6
box house glow-t C@skin 50-200 -3.8 3.8 8.58-E-E 8.58 -11 -5.6
box house garden-door-frame L@frame 50 -1.42 -.18 9.04 11.32 9 9.02 e 0 0 .15 .15
box house garden-door C@glass 50-200 -1.3 -.3 9.1 11.2 9 9+P e .1
box house window-wc C@glass 50-200 -3.12 -2.52 10.5 11.1 9 9+P e .08
box house net-tape M@fabric 50-500 -3.05 3.05 13.72/13.7/13.66/13.55 13.8 -3-t -3+t
{lights}
{arches}
{net}
box house roof-rail-s O@safety-glass 50-200 -4.13 4.13 12.6 13.3 -11.15-t -11.15+t
box house roof-rail-n O@safety-glass 50-200 -4.13 4.13 12.6 13.3 8.65-t 8.65+t
box house roof-rail-w O@safety-glass 50-200 -4.13-t -4.13+t 12.6 13.3 -11.1 8.6
box house roof-rail-e O@safety-glass 50-200 4.13-t 4.13+t 12.6 13.3 -11.1 7.14
""")
holes=lambda side:[(a,b,c,d) for _,a,b,c,d,_,_ in side]
prow=lambda y:-2.5 if y<5.58 else -5.5 if y<8.58 else -11.5
ground=lambda y:min(9,y/.4-8.4)
rows=beat(2.72,12.5,(.34,.5,.3,.62,.42,.36,.56),(.12,.2,.1,.16,.26,.12,.18))
few=beat(2.85,12.45,(.8,.62,1,.72,.9),(.26,.34,.2,.3))
SILLS=((2.6,3.1,-2.5),(5.6,6.1,-5.5),(8.6,9.1,-11.5),(11.7,12.6,-11.5))
for span,d,marks in (("50",.04,rows),("100",.06,few)):
    marks=[m for m in marks if all(abs(m[0]-s)>m[1]/2+.03 for s in (5.58,8.58))]
    h.ribs("f","house","rib-e","H@skin",span,4.5,4.5+d,marks,(prow,ground),holes(EAST)+[(7.14,8.24,12.25,12.6)],lying=True,least=.4)
    h.ribs("f","house","rib-w","H@skin",span,-4.5-d,-4.5,marks,(prow,ground),holes(WEST),lying=True,least=.4)
    h.ribs("e","house","rib-n","H@skin",span,9,9+d,[m for m in marks if m[0]>9.1],(-4.5,4.5),[(-1.42,-.18,9,11.32),(-3.12,-2.52,10.5,11.1)],lying=True,least=.4)
    for k,(lo,hi,z) in enumerate(SILLS):
        h.ribs("e","house",f"rib-front-{k}","H@skin",span,z-d,z,[m for m in marks if lo<m[0]-m[1]/2 and m[0]+m[1]/2<hi],(-4.5,4.5),lying=True)
    h.ribs("e","house","rib-cellar","H@skin",span,.5-d,.5,beat(.35,2.45,(.42,.6,.5) if span=="50" else (.9,.8),(.14,.2,.1) if span=="50" else (.3,.24)),(-4.1,4.1),[(-3.85,-.25,0,2.5),(2.15,3.97,0,2.5)],lying=True,margin=.05,least=.2)
h.why=('the house is its three stepping storeys (wall pair, prow, loggia pane and rail each) with one pane per chosen window, the lying ribs, the slope with its contour lines, the garden stair whose treads and balustrade are the only way up, the court with its net and arches, the veranda and the court stair; each remains one part','das Haus sind seine drei vortretenden Geschosse (je Wandpaar, Bug, Loggiascheibe und Geländer) mit einer Scheibe je gewähltem Fenster, die liegenden Rippen, der Hang mit seinen Höhenlinien, die Gartentreppe, deren Stufen und Geländer der einzige Weg hinauf sind, das Feld mit Netz und Bögen, die Veranda und die Platztreppe; jedes bleibt ein Teil')
NOTES=["A basalt-dark hull of three bridge storeys that step out of the 40 % slope, wrapped in lying ribs of irregular height that turn every corner at one level; few cyan lights in its long walls, each set for a room, a glass loggia behind every prow; on the roof a badminton court of light under seven equal cyan pipe arches, behind it the larch veranda, the steel stair and the garden stair","Ein basaltdunkler Rumpf aus drei Brückengeschossen, die aus dem 40-%-Hang treten, umwickelt mit liegenden Rippen unregelmäßiger Höhe, die jede Ecke auf einer Höhe umlaufen; wenige cyanfarbene Lichter in den Längswänden, jedes für einen Raum gesetzt, hinter jedem Bug eine gläserne Loggia; auf dem Dach ein Badmintonfeld aus Licht unter sieben gleichen cyanfarbenen Rohrbögen, dahinter die Lärchenveranda, die Stahltreppe und die Gartentreppe","Plan, levels, the overhangs of 3, 3 and 6 m, the slope and every opening of the house at its true place; the lower edge of every prow chamfered, each arch one line of plumb foot, half circle and plumb foot","Grundriss, Höhen, die Überstände von 3, 3 und 6 m, der Hang und jede Öffnung des Hauses am wahren Ort; die Unterkante jedes Bugs gefast, jeder Bogen eine Linie aus lotrechtem Fuß, Halbkreis und lotrechtem Fuß"]
h.run(NOTES,
[["The lying ribs as about a quarter as many, broader bands, cut at the openings; loggia fronts as four panes, the sliding leaf lit; court with its lines, badminton net, tunnel net as eight lines along and one thin hoop per bay","Die liegenden Rippen als etwa ein Viertel so viele, breitere Bänder, an den Öffnungen unterbrochen; Loggiafronten aus vier Scheiben, der Schiebeflügel leuchtet; Feld mit seinen Linien, Badmintonnetz, Tunnelnetz als acht Längslinien und ein dünner Reif je Feld","Rooms, stairs, lift, wall layers, sills, veranda footings, most of the net mesh, second handrail of the court stair","Räume, Treppen, Aufzug, Wandschichten, Fensterbänke, Fundamente der Veranda, der größte Teil der Netzmaschen, zweiter Handlauf der Platztreppe"],
["Half as many ribs, twice as high, two panes per loggia front, fewer treads and posts of the garden stair, tunnel net as four lines","Halb so viele Rippen, doppelt so hoch, zwei Scheiben je Loggiafront, weniger Stufen und Pfosten der Gartentreppe, Tunnelnetz als vier Linien","Window frames, rail lights, net hoops, board lines","Fensterrahmen, Geländerlichter, Netzreifen, Dielenlinien"],
["One smooth wall per storey and side, small windows enlarged at their place, one pane per loggia, arches and five purlins without the net","Eine glatte Wand je Geschoss und Seite, kleine Fenster an ihrem Ort vergrößert, eine Scheibe je Loggia, Bögen und fünf Pfetten ohne Netz","Ribs, frames, tunnel net, garage door lines, bedside window","Rippen, Rahmen, Tunnelnetz, Linien des Garagentors, Bettfenster"],
["Dark storeys with their glass loggias, three enlarged lights per bridge wall, the arches, the court outline, two treads per flight","Dunkle Geschosse mit ihren gläsernen Loggien, drei vergrößerte Lichter je Brückenwand, die Bögen, der Umriss des Felds, zwei Stufen je Lauf","Purlins, roof guards, doors, under-glow, small windows, veranda posts","Pfetten, Dachgeländer, Türen, Unterlicht, kleine Fenster, Verandapfosten"]])
