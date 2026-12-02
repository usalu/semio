"""🧊 Stacked granite kerbs beside a prepared bed"""
from plant_studio import Plant
s=Plant("reclaimed-granite-kerbs","granite","clamp-steel","🧱️components")
s.cut("""
crystal bearers bearers D@softwood|.15 .65 0 .1 -.937 .013 .019 .16|.15 .65 0 .1 -.937 .013 .019 .16|.15 .65 0 .1 -.937 .013 .019 .16|.15 .65 0 .1 -.937 .013 .019 .16
crystal battens separator L@softwood|.16 .64 .4 .45 -.887 -.037 .012 .15|.16 .64 .4 .45 -.887 -.037 .012 .15|.16 .64 .4 .45 -.887 -.037 .012 .15|.16 .64 .4 .45 -.887 -.037 .012 .15
crystal kerb-1 lower-a H|0 1.2 .08 .4 -.837 -.667 .021 .17|0 1.2 .08 .4 -.837 -.667 .026 .17|0 1.2 .08 .4 -.837 -.667 .031 .17|0 1.2 .08 .4 -.837 -.667 .037 .17
crystal kerb-2 lower-b L|0 .95 .1 .4 -.637 -.487 .021 .17|0 .95 .1 .4 -.637 -.487 .021 .17|0 .95 .1 .4 -.637 -.487 .021 .17|0 .95 .1 .4 -.637 -.487 .021 .17
crystal kerb-3 lower-c H|0 1.1 .08 .4 -.438 -.287 .021 .17|0 1.1 .08 .4 -.438 -.287 .021 .17|0 1.1 .08 .4 -.438 -.287 .021 .17|0 1.1 .08 .4 -.438 -.287 .021 .17
crystal kerb-4 lower-d L|0 .85 .1 .4 -.238 -.087 .021 .17|0 .85 .1 .4 -.238 -.087 .021 .17|0 .85 .1 .4 -.238 -.087 .021 .17|0 .85 .1 .4 -.238 -.087 .021 .17
crystal kerb-5 upper-a L|0 1 .43 .75 -.837 -.667 .024 .19|0 1 .43 .75 -.837 -.667 .03 .19|0 1 .43 .75 -.837 -.667 .038 .19|0 1 .43 .75 -.837 -.667 .045 .19
crystal kerb-6 upper-b H|0 1.15 .43 .75 -.637 -.467 .024 .19|0 1.15 .43 .75 -.637 -.467 .024 .19|0 1.15 .43 .75 -.637 -.467 .024 .19|0 1.15 .43 .75 -.637 -.467 .024 .19
crystal kerb-7 upper-c L|0 .80 .45 .75 -.438 -.287 .024 .19|0 .80 .45 .75 -.438 -.287 .024 .19|0 .80 .45 .75 -.438 -.287 .024 .19|0 .80 .45 .75 -.438 -.287 .024 .19
crystal kerb-8 upper-d H|0 1.10 .43 .75 -.238 -.087 .024 .19|0 1.10 .43 .75 -.238 -.087 .024 .19|0 1.10 .43 .75 -.238 -.087 .024 .19|0 1.10 .43 .75 -.238 -.087 .024 .19
crystal bed bedding D@bed-concrete|-.95 2.30 0 .35 .487 .938 .039 .15|-.95 2.30 0 .35 .487 .938 .039 .15|-.95 2.30 0 .35 .487 .938 .039 .15|-.95 2.30 0 .35 .487 .938 .039 .15
crystal clamp grab L|.44 .56 .75 1.31 -.872 -.653 .026 .19|.44 .56 .75 1.31 -.872 -.653 .026 .19|.44 .56 .75 1.31 -.872 -.653 .026 .19|.44 .56 .75 1.31 -.872 -.653 .026 .19
crystal clamp-arm-a cheek O|.425 .575 .62 1.10 -.877 -.852 .008 .15|.425 .575 .62 1.10 -.877 -.852 .008 .15|.425 .575 .62 1.10 -.877 -.852 .008 .15|.425 .575 .62 1.10 -.877 -.852 .008 .15
crystal clamp-arm-b cheek-b O|.425 .575 .62 1.10 -.673 -.648 .008 .15|.425 .575 .62 1.10 -.673 -.648 .008 .15|.425 .575 .62 1.10 -.673 -.648 .008 .15|.425 .575 .62 1.10 -.673 -.648 .008 .15
crystal sling strap C|.457 .543 1.27 2.006 -.776 -.749 .009 .16|.457 .543 1.27 2.006 -.776 -.749 .009 .16|.457 .543 1.27 2.006 -.776 -.749 .009 .16|.457 .543 1.27 2.006 -.776 -.749 .009 .16
""")
s.finish(["Stacked granite kerbs beside a prepared bed","Granitbordstapel neben vorbereitetem Bett","Eight separate stones and suspended grab above a bedding strip","Acht einzelne Steine und hängender Greifer neben Bettungsstreifen"],[["Eight kerb lengths","Acht Bordsteinlängen","Stone pits","Steinporen"],["Split grab cheeks","Geteilte Greiferwangen","Clamp bolts","Greiferbolzen"],["Broader sawn corners","Breitere Schnittkanten","Mortar crust","Mörtelkruste"],["Heavy upper kerbs","Kräftige obere Bordsteine","Packing grain","Holzmaserung"]])
