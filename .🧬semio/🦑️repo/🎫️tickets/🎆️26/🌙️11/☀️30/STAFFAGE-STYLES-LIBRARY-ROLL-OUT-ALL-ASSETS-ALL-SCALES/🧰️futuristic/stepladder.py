"""🧊 A folding stepladder opens beneath a raised safety handle."""
from plant_studio import Plant
s=Plant("stepladder","alu-mill","steel-zinc","🪑️objects")
s.cut("""
sail front-frame climb-l H|-.235 -.19 .436 0 .509 0 -.188 1.68 -.255 1.65 -.22 1.53|-.235 -.19 .436 0 .509 0 -.188 1.68 -.255 1.65 -.23 1.53|-.235 -.19 .436 0 .509 0 -.188 1.68 -.255 1.65 -.24 1.53|-.235 -.19 .436 0 .509 0 -.188 1.68 -.255 1.65 -.25 1.53
sail rear-frame prop-l L|-.215 -.166 -.509 0 -.44 0 -.066 1.33 -.126 1.33 -.163 1.21|-.215 -.166 -.509 0 -.44 0 -.066 1.33 -.126 1.33 -.17 1.21|-.215 -.166 -.509 0 -.44 0 -.066 1.33 -.126 1.33 -.18 1.21|-.215 -.166 -.509 0 -.44 0 -.066 1.33 -.126 1.33 -.19 1.21
sail front-frame climb-r H|.19 .235 .436 0 .509 0 -.188 1.68 -.255 1.65 -.22 1.53|.19 .235 .436 0 .509 0 -.188 1.68 -.255 1.65 -.23 1.53|.19 .235 .436 0 .509 0 -.188 1.68 -.255 1.65 -.24 1.53|.19 .235 .436 0 .509 0 -.188 1.68 -.255 1.65 -.25 1.53
sail rear-frame prop-r L|.166 .215 -.509 0 -.44 0 -.066 1.33 -.126 1.33 -.163 1.21|.166 .215 -.509 0 -.44 0 -.066 1.33 -.126 1.33 -.17 1.21|.166 .215 -.509 0 -.44 0 -.066 1.33 -.126 1.33 -.18 1.21|.166 .215 -.509 0 -.44 0 -.066 1.33 -.126 1.33 -.19 1.21
crystal front-frame step-bottom L|0.297 0.412 0.258 0.301 -.221 .221 .011 .14|0.297 0.412 0.258 0.301 -.221 .221 .014 .17|0.297 0.412 0.258 0.301 -.221 .221 .018 .20|0.297 0.412 0.258 0.301 -.221 .221 .024 .23
crystal front-frame step-middle L|0.187 0.302 0.511 0.554 -.221 .221 .011 .14|0.187 0.302 0.511 0.554 -.221 .221 .014 .17|0.187 0.302 0.511 0.554 -.221 .221 .018 .20|0.187 0.302 0.511 0.554 -.221 .221 .024 .23
crystal front-frame step-third L|0.073 0.188 0.767 0.81 -.221 .221 .011 .14|0.073 0.188 0.767 0.81 -.221 .221 .014 .17|0.073 0.188 0.767 0.81 -.221 .221 .018 .20|0.073 0.188 0.767 0.81 -.221 .221 .024 .23
crystal platform worktop C|-.186 .064 1.029 1.060 -.145 .145 .009 .14|-.186 .064 1.024 1.060 -.145 .145 .012 .17|-.186 .064 1.017 1.060 -.145 .145 .016 .20|-.186 .064 1.006 1.060 -.145 .145 .02 .23
crystal front-frame grip O|-.255 -.185 1.619 1.680 -.235 .235 .014 .14|-.255 -.185 1.613 1.680 -.235 .235 .018 .17|-.255 -.185 1.604 1.680 -.235 .235 .023 .20|-.255 -.185 1.593 1.680 -.235 .235 .029 .23
crystal spreader-rear spreader H|-.329 -.024 .518 .542 -.193 -.153 .008 .14|-.329 -.024 .514 .542 -.193 -.153 .011 .17|-.329 -.024 .508 .542 -.193 -.153 .014 .20|-.329 -.024 .498 .542 -.193 -.153 .018 .23
crystal spreader-front tie H|-.048 .256 .518 .542 -.193 -.153 .008 .14|-.048 .256 .514 .542 -.193 -.153 .011 .17|-.048 .256 .508 .542 -.193 -.153 .014 .20|-.048 .256 .498 .542 -.193 -.153 .018 .23
""")
s.finish(["A folding stepladder opens beneath a raised safety handle.","Eine Klappleiter öffnet sich unter einem hohen Haltebügel.","The front steps rise past a folding work platform above two rear props.","Die vorderen Stufen führen über zwei hinteren Stützen zu einer Klappplattform."],[["Separate steps and platform","Einzelstufen und Plattform","Rivet heads","Nietköpfe"],["Tall handrail","Hoher Handlauf","Tread grooves","Trittrillen"],["Two braced frames","Zwei Strebrahmen","Small fittings","Kleine Beschläge"],["High A profile","Hohes A-Profil","Surface marks","Oberflächenspuren"]])
