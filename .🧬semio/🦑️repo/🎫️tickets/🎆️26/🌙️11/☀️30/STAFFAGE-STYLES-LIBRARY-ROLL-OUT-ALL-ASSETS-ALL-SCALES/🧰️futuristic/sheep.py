"""🧊 A broad fleece mantle surrounds the sheep’s narrow face and short dock."""
from plant_studio import Plant
s=Plant("sheep","fleece","short-hair","🐕️animals")
s.cut("""
crystal lumbar rump H |-.165 .425 -.276 .187 -.216 .218 .116 .15|-.167 .432 -.279 .188 -.219 .221 .122 .17|-.17 .441 -.281 .19 -.22 .222 .129 .20|-.193 .452 -.285 .193 -.221 .222 .138 .23
crystal thorax fleece L |.253 .788 -.279 .184 -.218 .222 .124 .16|.246 .792 -.281 .186 -.224 .224 .13 .18|.237 .798 -.284 .188 -.222 .223 .139 .20|.225 .806 -.289 .192 -.222 .222 .15 .23
turn neck bib H |.77 -.077 .096 .12 .131 .299 .077|.78 -.083 .10 .124 .133 .302 .080|.79 -.091 .105 .129 .135 .306 .083|.8 -.099 .11 .135 .138 .311 .087
turn head face O |.78 -.040 .036 .029 .077 .128 .070 .240 .027|.79 -.044 .038 .030 .069 .132 .071 .237 .029|.80 -.048 .041 .032 .069 .136 .073 .240 .031|.81 -.054 .044 .035 .069 .140 .075 .248 .033
beam ear-n left-ear M@bare-skin |-.007 .039 -.04 -.132 .014 .010 .013|-.010 .042 -.038 -.134 .016 .011 .014|-.014 .045 -.036 -.135 .018 .012 .015|-.018 .049 -.034 -.136 .020 .014 .017
beam ear-f right-ear M@bare-skin |-.007 .039 .04 .132 .014 .010 .013|-.010 .042 .038 .134 .016 .011 .014|-.014 .045 .036 .135 .018 .012 .015|-.018 .049 .034 .136 .020 .014 .017
turn tail-1 dock H |.82 -.011 .034 .067 .048 .205 .017|.84 -.014 .036 .07 .049 .207 .019|.86 -.018 .039 .073 .050 .210 .021|.88 -.022 .042 .077 .052 .216 .024
turn thigh-hn thigh-n L |.69 -.032 .076 .073 .082 .206 .046|.70 -.037 .080 .077 .084 .210 .049|.71 -.044 .084 .081 .086 .215 .052|.72 -.052 .089 .087 .089 .221 .056
turn thigh-hf thigh-f L |.69 -.032 .076 .073 .082 .206 .046|.70 -.037 .080 .077 .084 .210 .049|.71 -.044 .084 .081 .086 .215 .052|.72 -.052 .089 .087 .089 .221 .056
turn shank-hn hock-n H |.81 -.028 .047 .229 .031|.83 -.033 .050 .233 .033|.85 -.039 .053 .238 .036|.87 -.046 .057 .244 .039
turn shank-hf hock-f H |.81 -.028 .047 .229 .031|.83 -.033 .050 .233 .033|.85 -.039 .053 .238 .036|.87 -.046 .057 .244 .039
turn metatarsus-hn rear-cannon-n V |.78 -.016 .026 .19 .017|.80 -.02 .028 .194 .019|.82 -.025 .030 .198 .021|.84 -.03 .033 .204 .024
turn metatarsus-hf rear-cannon-f V |.78 -.016 .026 .19 .017|.80 -.02 .028 .194 .019|.82 -.025 .030 .198 .021|.84 -.03 .033 .204 .024
turn pastern-hn ankle-n L@short-hair |.94 -.009 .017 .071 .014|.96 -.012 .018 .074 .015|.98 -.016 .020 .077 .017|1 -.02 .022 .081 .019
turn pastern-hf ankle-f L@short-hair |.94 -.009 .017 .071 .014|.96 -.012 .018 .074 .015|.98 -.016 .020 .077 .017|1 -.02 .022 .081 .019
turn hoof-hn rear-hoof-n M@hoof-horn |1.07 -.008 .016 .021 .024 .031 .012|1.08 -.011 .018 .022 .025 .032 .013|1.09 -.014 .020 .023 .026 .033 .014|1.10 -.018 .022 .025 .028 .034 .015
turn hoof-hf rear-hoof-f M@hoof-horn |1.07 -.008 .016 .021 .024 .031 .012|1.08 -.011 .018 .022 .025 .032 .013|1.09 -.014 .020 .023 .026 .033 .014|1.10 -.018 .022 .025 .028 .034 .015
turn humerus-fn arm-n H |.68 -.041 .061 .073 .070 .166 .037|.69 -.047 .065 .077 .072 .170 .040|.7 -.053 .069 .081 .075 .175 .043|.71 -.06 .073 .086 .078 .181 .047
turn humerus-ff arm-f H |.68 -.041 .061 .073 .070 .166 .037|.69 -.047 .065 .077 .072 .170 .040|.7 -.053 .069 .081 .075 .175 .043|.71 -.06 .073 .086 .078 .181 .047
turn forearm-fn foreleg-n L |.81 -.03 .040 .190 .025|.83 -.035 .043 .194 .027|.85 -.041 .046 .199 .030|.87 -.048 .050 .205 .033
turn forearm-ff foreleg-f L |.81 -.03 .040 .190 .025|.83 -.035 .043 .194 .027|.85 -.041 .046 .199 .030|.87 -.048 .050 .205 .033
turn metacarpus-fn front-cannon-n V |.88 -.015 .022 .151 .016|.90 -.019 .024 .154 .018|.92 -.024 .026 .158 .020|.94 -.030 .029 .163 .022
turn metacarpus-ff front-cannon-f V |.88 -.015 .022 .151 .016|.90 -.019 .024 .154 .018|.92 -.024 .026 .158 .020|.94 -.030 .029 .163 .022
turn pastern-fn wrist-n L@short-hair |.92 -.009 .017 .071 .014|.94 -.012 .019 .074 .015|.96 -.016 .021 .077 .017|.98 -.020 .023 .081 .019
turn pastern-ff wrist-f L@short-hair |.92 -.009 .017 .071 .014|.94 -.012 .019 .074 .015|.96 -.016 .021 .077 .017|.98 -.020 .023 .081 .019
turn hoof-fn front-hoof-n M@hoof-horn |1.06 -.009 .016 .020 .024 .030 .012|1.07 -.012 .018 .022 .025 .031 .013|1.09 -.015 .020 .024 .027 .032 .014|1.11 -.018 .022 .026 .029 .033 .015
turn hoof-ff front-hoof-f M@hoof-horn |1.06 -.009 .016 .020 .024 .030 .012|1.07 -.012 .018 .022 .025 .031 .013|1.09 -.015 .020 .024 .027 .032 .014|1.11 -.018 .022 .026 .029 .033 .015
""")
s.finish(["A broad fleece mantle surrounds the sheep’s narrow face and short dock.","Ein breiter Wollmantel umschließt das schmale Gesicht und den kurzen Schwanz des Schafs.","Two fleece masses span the trunk above thin lower legs and cloven hooves.","Zwei Wollkörper überspannen den Rumpf über schmalen Unterläufen und gespaltenen Hufen."],[["Layered fleece and projecting ears","Gestufte Wolle und abstehende Ohren","Individual curls","Einzelne Locken"],["Twin mantle panels and a short dock","Zwei Mantelfelder und kurzer Schwanz","Muzzle texture","Maultextur"],["Deep trunk and slim dark cannons","Tiefer Rumpf und dünne dunkle Läufe","Toe edges","Zehenkanten"],["Broad fleece shell and pendant head","Breite Wollschale und hängender Kopf","Wool markings","Wollzeichnung"]])
