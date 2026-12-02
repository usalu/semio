"""🧊 Cantilever extractor over a wide filter plane"""
from plant_studio import Plant
s=Plant("kitchen-extractor-hood","stainless-steel","lamp-diffuser","🔌️appliances")
s.cut("""
sail canopy canopy H|-.45 .45 0 0 .50 0 .50 .055 .20 .246 0 .246|-.45 .45 0 0 .50 0 .50 .055 .20 .246 0 .246|-.45 .45 0 0 .50 0 .50 .055 .20 .246 0 .246|-.45 .45 0 0 .50 0 .50 .055 .20 .246 0 .246
crystal canopy filter D@filter-mesh|.039 .443 .001 .014 -.405 .405 .006 .17|.039 .443 .001 .014 -.405 .405 .008 .17|.039 .443 .001 .014 -.405 .405 .01 .17|.039 .443 .001 .014 -.405 .405 .013 .17
crystal canopy lamp O|.421 .504 .021 .046 -.26 .26 .007 .21|.421 .5 .021 .046 -.26 .26 .007 .21|.421 .5 .021 .046 -.26 .26 .007 .21|.421 .5 .021 .046 -.26 .26 .007 .21
turn blower-wheel wheel C|1 -.034 .052 -.02 .067 .025 .064 .034 .048|1 -.034 .052 -.02 .067 .025 .064 .034 .048|1 -.034 .052 -.02 .067 .025 .064 .034 .048|1 -.034 .052 -.02 .067 .025 .064 .034 .048
crystal chimney flue L|0 .19 .246 .646 -.125 .125 .021 .17|0 .19 .246 .646 -.125 .125 .026 .17|0 .19 .246 .646 -.125 .125 .031 .17|0 .19 .246 .646 -.125 .125 .036 .17
crystal chimney-top extension H|0 .182 .627 .915 -.12 .12 .019 .2|0 .182 .627 .915 -.12 .12 .022 .2|0 .182 .627 .915 -.12 .12 .026 .2|0 .182 .627 .915 -.12 .12 .029 .2
""")
s.finish(["Cantilever extractor over a wide filter plane","Kragende Abzugshaube über breiter Filterfläche","A triangular canopy meets a narrow telescopic chimney","Dreieckige Haube unter schmalem Teleskopkamin"],[["Inset filter panel","Eingesetzte Filterplatte","Mesh perforations","Filterlochung"],["Flush downlight","Bündiges Arbeitslicht","Control labels","Bedienbeschriftung"],["Broader chimney corners","Breitere Kaminkanten","Lamp seams","Lichtfugen"],["Deep chimney facets","Tiefe Kaminfacetten","Filter fittings","Filterbeschläge"]])
