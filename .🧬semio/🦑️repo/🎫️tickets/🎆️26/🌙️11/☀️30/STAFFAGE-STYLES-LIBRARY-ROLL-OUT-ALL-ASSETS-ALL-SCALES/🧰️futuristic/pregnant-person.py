"""🔷 A pregnant pedestrian wears a segmented maternity shell wrapped by a luminous support band."""
from measured_plates import Model
s=Model("pregnant-person","knit-wool-sweater")
s.draw("""
side torso tunic H |-202 202 -326 -111 -265 -177 122 -172 299 -66 297 64 193 159 -242 162 -325 111|-203 203 -327 -106 -259 -178 130 -173 300 -62 294 70 189 160 -237 163 -326 106|-204 204 -327 -101 -251 -178 141 -174 300 -58 291 76 185 162 -231 163 -326 102|-205 205 -327 -97 -243 -179 151 -174 300 -53 288 82 182 163 -226 163 -326 99
tube belly maternity-panel L |1.03 148 161 182 169 228 151 270 106 295 40|1.04 149 162 188 168 242 142 295 43|1.05 149 166 209 160 295 48|1.06 149 167 215 157 295 53
tube belly support-band C |1.05 195 167 213 164|1.06 191 168 218 163|1.07 186 169 225 160|1.07 180 170 235 156
bar pelvis seat D |-105 89 139 183|-106 89 140 184|-106 89 142 185|-106 89 143 185
bar neck collar D |-19 104 56 55|-20 105 57 56|-20 105 57 56|-20 105 58 56
side head cranial-cap H |-89 89 -71 -46 -31 -99 101 -100 159 -58 163 40 112 98 -39 99 -72 48|-90 90 -72 -44 -27 -100 105 -100 160 -54 163 46 107 99 -36 100 -72 50|-90 90 -72 -41 -23 -100 110 -100 160 -50 163 51 104 100 -33 100 -72 51|-90 90 -72 -38 -19 -100 115 -100 161 -45 163 54 100 100 -31 100 -72 53
tube arm* sweater-sleeve* H |.96 -12 63 53 64 315 47|.96 -13 64 315 47|.96 -13 64 315 48|.97 -13 64 315 49
box forearm* wrist* L |-51 -61 248 47 35 51|-52 -62 248 48 39 52|-53 -63 248 48 43 53|-53 -64 248 48 48 54
side hand* open-hand* D |-37 37 -13 -24 22 -37 123 -34 171 -9 169 21 128 38 25 39 -13 24|-38 38 -14 -23 25 -38 128 -34 172 -8 167 24 126 39 22 39 -14 24|-38 38 -14 -22 27 -38 133 -35 173 -7 166 26 124 39 20 39 -14 24|-38 38 -14 -20 29 -38 136 -35 173 -6 165 27 121 39 19 39 -14 24
box thigh* leggings* D |-58 -104 441 85 51 88|-59 -105 440 86 55 88|-60 -106 440 86 61 89|-60 -106 440 86 67 89
tube shank* ankle-boot* H |.84 -19 65 88 69 360 45|.85 -20 67 360 46|.86 -20 67 360 47|.87 -20 68 360 48
floor foot* boot* D |-50 50 -68 0 124 0 135 25 94 63 9 153 -58 111|-50 50 -69 0 124 0 135 27 90 66 6 154 -59 109|-50 50 -69 0 124 0 135 29 86 69 3 155 -59 107|-50 50 -69 0 124 0 135 31 82 72 0 155 -59 105
box toe* toe* L |-11 0 84 74 13 49|-12 0 84 75 16 50|-12 0 84 75 19 50|-12 0 84 75 23 50
bar forearm-l wrist-emitter M |164 205 56 50|161 208 57 51|-|-
side torso shoulder-yoke L |-204 204 128 -169 192 -134 218 -88 172 -113 119 -146|-|-|-
""",{"thigh":"stretch-leggings","shank":"stretch-leggings","foot":"leather-ankle-boot","toe":"leather-ankle-boot"})
s.write(["A pregnant pedestrian wears a segmented maternity shell wrapped by a luminous support band.","Eine schwangere Person trägt eine gegliederte Umstandsschale mit leuchtendem Stützband."],["The curved front panel follows the belly joint while the hands remain free to touch the back or the abdomen.","Das gewölbte Vorderteil folgt dem Bauchgelenk, die Hände können Rücken oder Bauch berühren."],[["Five ring sections describe the rounded belly and its separate support band.","Fünf Ringquerschnitte beschreiben den Bauch mit separatem Stützband.","Knit texture.","Strickstruktur."],["Four ring sections and one light band carry the front profile.","Vier Querschnitte und ein Lichtband tragen das Vorderprofil.","Shoulder yoke.","Schulterpasse."],["Three planar transitions retain the belly volume.","Drei ebene Übergänge erhalten das Bauchvolumen.","Wrist emitter.","Handgelenksender."],["The broad light band wraps the front module.","Das breite Lichtband umgibt das Vorderteil.","Fine panel seams.","Feine Plattenfugen."]])
