"""🧊 A strapped upright piano stands on a low dolly beside its padded bench."""
from plant_studio import Plant
s=Plant("used-upright-piano","walnut-veneer-aged","brass-tarnished","🪑️objects")
s.cut("""
crystal case cabinet H|.00 .375 .113 1.338 -.75 .75 .028 .17|.00 .375 .113 1.338 -.75 .75 .037 .17|.00 .375 .113 1.338 -.75 .75 .046 .17|.00 .375 .113 1.338 -.75 .75 .058 .17
crystal case keybed L|.30 .60 .774 .839 -.681 .681 .016 .18|.30 .60 .774 .839 -.681 .681 .021 .18|.30 .60 .774 .839 -.681 .681 .027 .18|.30 .60 .774 .839 -.681 .681 .034 .18
crystal case keys C@keytop-acrylic-yellowed|.42 .598 .835 .857 -.61 .61 .008 .17|.42 .598 .835 .857 -.61 .61 .011 .17|.42 .598 .835 .857 -.61 .61 .015 .17|.42 .598 .835 .857 -.61 .61 .018 .17
crystal fallboard fall O|.420 .597 .827 .876 -.608 .609 .012 .17|.420 .597 .827 .876 -.608 .609 .016 .17|.420 .597 .827 .876 -.608 .609 .020 .17|.420 .597 .827 .876 -.608 .609 .024 .17
crystal lid lid H|0 .375 1.338 1.363 -.75 .75 .009 .17|0 .375 1.338 1.363 -.75 .75 .012 .17|0 .375 1.338 1.363 -.75 .75 .016 .17|0 .375 1.338 1.363 -.75 .75 .019 .17
crystal dolly skate D@birch-plywood|.04 .52 0 .113 -.70 .70 .022 .18|.04 .52 0 .113 -.70 .70 .028 .18|.04 .52 0 .113 -.70 .70 .035 .18|.04 .52 0 .113 -.70 .70 .041 .18
crystal strap strap O@polyester-webbing|.18 .23 .084 1.36 -.777 -.733 .01 .17|.18 .23 .084 1.36 -.777 -.733 .012 .17|.18 .23 .084 1.36 -.777 -.733 .015 .17|.18 .23 .084 1.36 -.752 -.733 .018 .17
crystal bench bench H@vinyl-foam|.597 .927 .407 .475 -.28 .28 .022 .18|.597 .927 .407 .475 -.28 .28 .027 .18|.597 .927 .407 .475 -.28 .28 .033 .18|.597 .927 .407 .475 -.28 .28 .04 .18
crystal bench leg-near-right L@beech-stained|0.627 0.661 0 .428 -0.24 -0.205 .007 .17|0.627 0.661 0 .428 -0.24 -0.205 .009 .17|0.627 0.661 0 .428 -0.24 -0.205 .011 .17|0.627 0.661 0 .428 -0.24 -0.205 .013 .17
crystal bench leg-near-left L@beech-stained|0.627 0.661 0 .428 0.2 0.23500000000000001 .007 .17|0.627 0.661 0 .428 0.2 0.23500000000000001 .009 .17|0.627 0.661 0 .428 0.2 0.23500000000000001 .011 .17|0.627 0.661 0 .428 0.2 0.23500000000000001 .013 .17
crystal bench leg-far-right L@beech-stained|0.89 0.924 0 .428 -0.24 -0.205 .007 .17|0.89 0.924 0 .428 -0.24 -0.205 .009 .17|0.89 0.924 0 .428 -0.24 -0.205 .011 .17|0.89 0.924 0 .428 -0.24 -0.205 .013 .17
crystal bench leg-far-left L@beech-stained|0.89 0.924 0 .428 0.2 0.23500000000000001 .007 .17|0.89 0.924 0 .428 0.2 0.23500000000000001 .009 .17|0.89 0.924 0 .428 0.2 0.23500000000000001 .011 .17|0.89 0.924 0 .428 0.2 0.23500000000000001 .013 .17
crystal pedal-soft pedal-soft O@brass-tarnished|.238 .572 .192 .216 -0.133 -0.107 .005 .18|.238 .572 .192 .216 -0.133 -0.107 .007 .18|.238 .572 .192 .216 -0.133 -0.107 .009 .18|.238 .572 .192 .216 -0.133 -0.107 .011 .18
crystal pedal-mute pedal-mute O@brass-tarnished|.238 .572 .192 .216 -0.013 0.013 .005 .18|.238 .572 .192 .216 -0.013 0.013 .007 .18|.238 .572 .192 .216 -0.013 0.013 .009 .18|.238 .572 .192 .216 -0.013 0.013 .011 .18
crystal pedal-sustain pedal-sustain O@brass-tarnished|.238 .572 .192 .216 0.107 0.133 .005 .18|.238 .572 .192 .216 0.107 0.133 .007 .18|.238 .572 .192 .216 0.107 0.133 .009 .18|.238 .572 .192 .216 0.107 0.133 .011 .18
""")
s.finish(["A strapped upright piano stands on a low dolly beside its padded bench.","Ein gegurtetes Klavier steht auf einem Rollbrett neben seiner gepolsterten Bank.","The keyboard projects above three pedals across the front of the tall cabinet.","Die Klaviatur ragt über drei Pedalen aus der Vorderseite des hohen Gehäuses."],[["Bench legs and pedal trio","Bankbeine und drei Pedale","Key joints","Tastenfugen"],["Fallboard and strap","Tastenklappe und Gurt","Ratchet teeth","Ratschenzähne"],["Raised cabinet on dolly","Erhöhter Korpus auf Rollbrett","Castor axles","Rollenachsen"],["Upright piano and bench","Klavier und Bank","Veneer checks","Furnierrisse"]])
