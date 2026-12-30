"""🧰 Ten used motorised valves in a slatted crate on a pallet: yellowed actuator boxes over navy bodies, the one valve that is lifted out lit cyan, every cut signal cable a magenta tick.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-motorised-valve-crate", "crate-timber", "actuator-abs", "🧱️components")
s.cut("""
sail pallet runner-right D@pallet-timber|-.4 -.3 0 .01 .01 0 1.19 0 1.2 .01 1.2 .1 1.055 .1 1.055 .022 .6725 .022 .6725 .1 .5275 .1 .5275 .022 .145 .022 .145 .1 0 .1|-.4 -.3 0 .02 .02 0 1.18 0 1.2 .02 1.2 .1 1.05 .1 1.05 .025 .68 .025 .68 .1 .52 .1 .52 .025 .15 .025 .15 .1 0 .1|-|-
sail pallet runner-centre D@pallet-timber|-.0725 .0725 0 .01 .01 0 1.19 0 1.2 .01 1.2 .1 1.055 .1 1.055 .022 .6725 .022 .6725 .1 .5275 .1 .5275 .022 .145 .022 .145 .1 0 .1|-.0725 .0725 0 .02 .02 0 1.18 0 1.2 .02 1.2 .1 1.05 .1 1.05 .025 .68 .025 .68 .1 .52 .1 .52 .025 .15 .025 .15 .1 0 .1|-|-
sail pallet runner-left D@pallet-timber|.3 .4 0 .01 .01 0 1.19 0 1.2 .01 1.2 .1 1.055 .1 1.055 .022 .6725 .022 .6725 .1 .5275 .1 .5275 .022 .145 .022 .145 .1 0 .1|.3 .4 0 .02 .02 0 1.18 0 1.2 .02 1.2 .1 1.05 .1 1.05 .025 .68 .025 .68 .1 .52 .1 .52 .025 .15 .025 .15 .1 0 .1|-|-
sail pallet deck L@pallet-timber|-.4 .4 0 .1 1.2 .1 1.2 .134 1.19 .144 .01 .144 0 .134|-.4 .4 0 .1 1.2 .1 1.2 .124 1.18 .144 .02 .144 0 .124|-|-
sail pallet pallet-feet D@pallet-timber|-|-|-.4 .4 0 0 .16 0 .16 .094 .52 .094 .52 0 .68 0 .68 .094 1.04 .094 1.04 0 1.2 0 1.2 .144 0 .144|-
sail pallet pallet-slab D@pallet-timber|-|-|-|-.4 .4 0 .05 .05 0 1.15 0 1.2 .05 1.2 .144 0 .144
sail crate floor D@crate-timber|-.38 .38 .02 .144 1.18 .144 1.18 .164 .02 .164|-.375 .375 .025 .144 1.175 .144 1.175 .169 .025 .169|-.35 .35 .05 .144 1.15 .144 1.15 .184 .05 .184|-
sail crate wool V@wood-wool|-.38 .38 .02 .164 1.18 .164 1.18 .208 1.1 .222 1 .208 .9 .224 .78 .21 .66 .222 .54 .208 .42 .224 .3 .21 .2 .222 .1 .208 .02 .218|-.375 .375 .025 .169 1.175 .169 1.175 .205 .98 .229 .79 .205 .6 .229 .41 .205 .22 .229 .025 .205|-.35 .35 .05 .184 1.15 .184 1.15 .214 .05 .214|-.3 .3 .1 .144 1.1 .144 1.1 .219 .1 .219
sail crate post-rear-right D@crate-timber|-.38 -.335 .02 .164 .065 .164 .065 .434 .055 .444 .02 .444|-.375 -.325 .025 .169 .075 .169 .075 .424 .055 .444 .025 .444|-|-
sail crate post-rear-left D@crate-timber|.335 .38 .02 .164 .065 .164 .065 .434 .055 .444 .02 .444|.325 .375 .025 .169 .075 .169 .075 .424 .055 .444 .025 .444|-|-
sail crate post-front-right D@crate-timber|-.38 -.335 1.135 .164 1.18 .164 1.18 .444 1.145 .444 1.135 .434|-.375 -.325 1.125 .169 1.175 .169 1.175 .444 1.145 .444 1.125 .424|-|-
sail crate post-front-left D@crate-timber|.335 .38 1.135 .164 1.18 .164 1.18 .444 1.145 .444 1.135 .434|.325 .375 1.125 .169 1.175 .169 1.175 .444 1.145 .444 1.125 .424|-|-
sail crate slat-left-1 H@crate-timber|.38 .4 0 .154 .01 .144 1.19 .144 1.2 .154 1.2 .204 1.19 .214 .01 .214 0 .204|.375 .4 0 .164 .02 .144 1.18 .144 1.2 .164 1.2 .194 1.18 .214 .02 .214 0 .194|-|-
sail crate slat-left-2 L@crate-timber|.38 .4 0 .269 .01 .259 1.19 .259 1.2 .269 1.2 .319 1.19 .329 .01 .329 0 .319|.375 .4 0 .279 .02 .259 1.18 .259 1.2 .279 1.2 .309 1.18 .329 .02 .329 0 .309|-|-
sail crate slat-left-3 H@crate-timber|.38 .4 0 .384 .01 .374 1.19 .374 1.2 .384 1.2 .434 1.19 .444 .01 .444 0 .434|.375 .4 0 .394 .02 .374 1.18 .374 1.2 .394 1.2 .424 1.18 .444 .02 .444 0 .424|-|-
sail crate slat-right-1 H@crate-timber|-.4 -.38 0 .154 .01 .144 1.19 .144 1.2 .154 1.2 .204 1.19 .214 .01 .214 0 .204|-.4 -.375 0 .164 .02 .144 1.18 .144 1.2 .164 1.2 .194 1.18 .214 .02 .214 0 .194|-|-
sail crate slat-right-2 L@crate-timber|-.4 -.38 0 .269 .01 .259 1.19 .259 1.2 .269 1.2 .319 1.19 .329 .01 .329 0 .319|-.4 -.375 0 .279 .02 .259 1.18 .259 1.2 .279 1.2 .309 1.18 .329 .02 .329 0 .309|-|-
sail crate slat-right-3 H@crate-timber|-.4 -.38 0 .384 .01 .374 1.19 .374 1.2 .384 1.2 .401 1.09 .409 1.2 .417 1.2 .434 1.19 .444 .01 .444 0 .434|-.4 -.375 0 .394 .02 .374 1.18 .374 1.2 .394 1.2 .396 1.05 .409 1.2 .422 1.2 .424 1.18 .444 .02 .444 0 .424|-|-
cross crate slat-rear-1 L@crate-timber|0 .02 0 -.38 0 .38 .07 .38 .07 -.38|0 .025 0 -.375 0 .375 .07 .375 .07 -.375|-|-
cross crate slat-rear-2 H@crate-timber|0 .02 .115 -.38 .115 .38 .185 .38 .185 -.38|0 .025 .115 -.375 .115 .375 .185 .375 .185 -.375|-|-
cross crate slat-rear-3 L@crate-timber|0 .02 .23 -.38 .23 .38 .3 .38 .3 -.38|0 .025 .23 -.375 .23 .375 .3 .375 .3 -.375|-|-
cross crate slat-front-1 L@crate-timber|1.18 1.2 0 -.38 0 .38 .07 .38 .07 -.38|1.175 1.2 0 -.375 0 .375 .07 .375 .07 -.375|-|-
cross crate slat-front-2 H@crate-timber|1.18 1.2 .115 -.38 .115 .38 .185 .38 .185 -.38|1.175 1.2 .115 -.375 .115 .375 .185 .375 .185 -.375|-|-
cross crate slat-front-3 L@crate-timber|1.18 1.2 .23 -.38 .23 .38 .3 .38 .3 -.38|1.175 1.2 .23 -.375 .23 .375 .3 .375 .3 -.375|-|-
sail crate chalk-lot O@crate-timber|-.401 -.391 .78 .39 .98 .39 .98 .428 .78 .428|-|-|-
sail crate wall-left H@crate-timber|-|-|.35 .4 0 .144 1.2 .144 1.2 .214 .05 .214 .05 .264 1.2 .264 1.2 .444 0 .444|-
cross crate wall-front L@crate-timber|-|-|1.15 1.2 0 -.35 0 .35 .3 .35 .3 -.35 .12 -.35 .12 .3 .07 .3 .07 -.35|-
sail crate wall-right H@crate-timber|-|-|-.4 -.35 0 .144 1.2 .144 1.2 .444 0 .444 0 .264 1.15 .264 1.15 .214 0 .214|-
cross crate wall-rear L@crate-timber|-|-|0 .05 0 -.35 0 .35 .07 .35 .07 -.3 .12 -.3 .12 .35 .3 .35 .3 -.35|-
slab crate walls-rear-left H@crate-timber|-|-|-|0 .3 0 -.4 .1 -.4 .1 .3 1.2 .3 1.2 .4 0 .4
slab crate walls-front-right L@crate-timber|-|-|-|0 .3 1.2 .3 1.1 .3 1.1 -.3 .1 -.3 .1 -.4 1.2 -.4
cross valves-threaded a1-run L@valve-bronze|.0875 .1925 .1195 .2288 .1195 .2512 .1037 .267 .0813 .267 .0655 .2512 .0655 .2288 .0813 .213 .1037 .213|-|-|-
slab valves-threaded a1-chest H@valve-bronze|.04 .1625 .171 .2272 .171 .2528 .1528 .271 .1272 .271 .109 .2528 .109 .2272 .1272 .209 .1528 .209|-|-|-
cross valves-threaded a1-hemp-rear O@valve-bronze|.089 .109 .1325 .2234 .1325 .2566 .12 .2691 .112 .325 .102 .322 .086 .28 .0759 .28 .0525 .2566 .0525 .2234 .0759 .2 .1091 .2|-|-|-
cross valves-threaded a1-hemp-front O@valve-bronze|.171 .191 .1325 .2234 .1325 .2566 .1091 .28 .0759 .28 .0525 .2566 .0525 .2234 .0759 .2 .084 .2 .097 .158 .107 .155 .12 .2109|-|-|-
facet valves-threaded a1-yoke D@plated-steel|.2337 .2462 .102 .1625 .178 .1625 .178 .2125 .1655 .2125 .1655 .175 .1145 .175 .1145 .2125 .102 .2125|-|-|-
facet valves-threaded a1-housing O@actuator-abs|.2 .28 .09 .2225 .1 .2125 .18 .2125 .19 .2225 .19 .2875 .17 .3075 .1 .3075 .09 .2975|.2 .28 .09 .2125 .19 .2125 .19 .2775 .16 .3075 .105 .3075 .09 .2925|.2 .28 .09 .2125 .19 .2125 .19 .2675 .15 .3075 .09 .3075|-
facet valves-threaded a1-lever D@plated-steel|.252 .268 .128 .3075 .198 .3075 .198 .3155 .194 .3195 .128 .3195|.248 .273 .128 .3075 .198 .3075 .198 .3225 .128 .3225|-|-
cross valves-threaded a1-cable M@pvc-cable|.151 .169 .24 .28 .198 .365 .216 .365 .258 .28|-|-|-
facet valves-threaded a1-body L@valve-bronze|-|.213 .267 .0875 .0655 .118 .0655 .118 .04 .162 .04 .162 .0655 .1925 .0655 .1925 .1195 .16 .1195 .16 .2125 .12 .2125 .12 .1195 .0875 .1195|.21 .27 .0875 .0625 .115 .0625 .115 .04 .165 .04 .165 .0625 .1925 .0625 .1925 .1225 .165 .1225 .165 .2125 .115 .2125 .115 .1225 .0875 .1225|-
cross valves-threaded a2-run L@valve-bronze|.2875 .3925 .1195 .2288 .1195 .2512 .1037 .267 .0813 .267 .0655 .2512 .0655 .2288 .0813 .213 .1037 .213|-|-|-
slab valves-threaded a2-chest H@valve-bronze|.04 .1625 .371 .2272 .371 .2528 .3528 .271 .3272 .271 .309 .2528 .309 .2272 .3272 .209 .3528 .209|-|-|-
cross valves-threaded a2-hemp-rear O@valve-bronze|.289 .309 .1325 .2234 .1325 .2566 .1091 .28 .0759 .28 .0525 .2566 .0525 .2234 .0759 .2 .088 .2 .108 .15 .117 .152 .123 .2139|-|-|-
cross valves-threaded a2-hemp-front O@valve-bronze|.371 .391 .1325 .2234 .1325 .2566 .1091 .28 .0759 .28 .0525 .2566 .0525 .2234 .0759 .2 .082 .2 .091 .163 .101 .16 .117 .2079|-|-|-
facet valves-threaded a2-yoke D@plated-steel|.2337 .2462 .302 .1625 .378 .1625 .378 .2125 .3655 .2125 .3655 .175 .3145 .175 .3145 .2125 .302 .2125|-|-|-
facet valves-threaded a2-housing O@actuator-abs|.2 .28 .29 .2225 .3 .2125 .38 .2125 .39 .2225 .39 .2875 .37 .3075 .3 .3075 .29 .2975|.2 .28 .29 .2125 .39 .2125 .39 .2775 .36 .3075 .305 .3075 .29 .2925|.2 .28 .29 .2125 .39 .2125 .39 .2675 .35 .3075 .29 .3075|-
facet valves-threaded a2-lever D@plated-steel|.252 .268 .328 .3075 .398 .3075 .398 .3155 .394 .3195 .328 .3195|.248 .273 .328 .3075 .398 .3075 .398 .3225 .328 .3225|-|-
cross valves-threaded a2-cable M@pvc-cable|.351 .369 .24 .28 .198 .365 .216 .365 .258 .28|-|-|-
facet valves-threaded a2-body L@valve-bronze|-|.213 .267 .2875 .0655 .318 .0655 .318 .04 .362 .04 .362 .0655 .3925 .0655 .3925 .1195 .36 .1195 .36 .2125 .32 .2125 .32 .1195 .2875 .1195|.21 .27 .2875 .0625 .315 .0625 .315 .04 .365 .04 .365 .0625 .3925 .0625 .3925 .1225 .365 .1225 .365 .2125 .315 .2125 .315 .1225 .2875 .1225|-
cross valves-threaded a3-run L@valve-bronze|.48 .6 .133 .2263 .133 .2537 .1137 .273 .0863 .273 .067 .2537 .067 .2263 .0863 .207 .1137 .207|-|-|-
slab valves-threaded a3-chest H@valve-bronze|.04 .178 .578 .2243 .578 .2557 .5557 .278 .5243 .278 .502 .2557 .502 .2243 .5243 .202 .5557 .202|-|-|-
cross valves-threaded a3-hemp-rear O@valve-bronze|.482 .502 .146 .2209 .146 .2591 .131 .2741 .12 .326 .11 .323 .095 .286 .0809 .286 .054 .2591 .054 .2209 .0809 .194 .1191 .194|-|-|-
cross valves-threaded a3-hemp-front O@valve-bronze|.578 .598 .146 .2209 .146 .2591 .1191 .286 .0809 .286 .054 .2591 .054 .2209 .0809 .194 .088 .194 .1 .154 .11 .152 .129 .2039|-|-|-
facet valves-threaded a3-yoke D@plated-steel|.2337 .2462 .502 .178 .578 .178 .578 .228 .5655 .228 .5655 .1905 .5145 .1905 .5145 .228 .502 .228|-|-|-
facet valves-threaded a3-housing O@actuator-abs|.2 .28 .49 .238 .5 .228 .58 .228 .59 .238 .59 .303 .57 .323 .5 .323 .49 .313|.2 .28 .49 .228 .59 .228 .59 .293 .56 .323 .505 .323 .49 .308|.2 .28 .49 .228 .59 .228 .59 .283 .55 .323 .49 .323|-
facet valves-threaded a3-lever D@plated-steel|.252 .268 .528 .323 .598 .323 .598 .331 .594 .335 .528 .335|.248 .273 .528 .323 .598 .323 .598 .338 .528 .338|-|-
cross valves-threaded a3-cable M@pvc-cable|.551 .569 .2555 .28 .2135 .365 .2315 .365 .2735 .28|-|-|-
facet valves-threaded a3-body L@valve-bronze|-|.207 .273 .48 .067 .514 .067 .514 .04 .566 .04 .566 .067 .6 .067 .6 .133 .56 .133 .56 .228 .52 .228 .52 .133 .48 .133|.207 .273 .48 .067 .515 .067 .515 .04 .565 .04 .565 .067 .6 .067 .6 .133 .565 .133 .565 .228 .515 .228 .515 .133 .48 .133|-
cross valves-threaded c1-run H@grey-cast-iron|.085 .215 .141 -.2549 .141 -.2251 .1199 -.204 .0901 -.204 .069 -.2251 .069 -.2549 .0901 -.276 .1199 -.276|-|-|-
slab valves-threaded c1-chest D@grey-cast-iron|.04 .189 .191 -.257 .191 -.223 .167 -.199 .133 -.199 .109 -.223 .109 -.257 .133 -.281 .167 -.281|-|-|-
cross valves-threaded c1-hemp-rear O@grey-cast-iron|.089 .109 .154 -.2603 .154 -.2197 .139 -.2047 .122 -.145 .112 -.148 .098 -.191 .0847 -.191 .056 -.2197 .056 -.2603 .0847 -.289 .1253 -.289|-|-|-
cross valves-threaded c1-hemp-front O@grey-cast-iron|.191 .211 .154 -.2603 .154 -.2197 .1253 -.191 .0847 -.191 .056 -.2197 .056 -.2603 .0847 -.289 .094 -.289 .106 -.332 .116 -.334 .137 -.2773|-|-|-
facet valves-threaded c1-yoke L@plated-steel|-.2462 -.2337 .112 .189 .188 .189 .188 .239 .1755 .239 .1755 .2015 .1245 .2015 .1245 .239 .112 .239|-|-|-
facet valves-threaded c1-housing O@actuator-abs|-.29 -.19 .088 .249 .098 .239 .202 .239 .212 .249 .212 .339 .192 .359 .098 .359 .088 .349|-.29 -.19 .088 .239 .212 .239 .212 .329 .182 .359 .103 .359 .088 .344|-.29 -.19 .088 .239 .212 .239 .212 .319 .172 .359 .088 .359|-
facet valves-threaded c1-lever D@plated-steel|-.228 -.212 .138 .359 .208 .359 .208 .367 .204 .371 .138 .371|-.232 -.207 .138 .359 .208 .359 .208 .374 .138 .374|-|-
cross valves-threaded c1-cable M@pvc-cable|.161 .179 .279 -.29 .237 -.375 .255 -.375 .297 -.29|-|-|-
facet valves-threaded c1-body H@grey-cast-iron|-|-.276 -.204 .085 .069 .121 .069 .121 .04 .179 .04 .179 .069 .215 .069 .215 .141 .17 .141 .17 .239 .13 .239 .13 .141 .085 .141|-.276 -.204 .085 .069 .125 .069 .125 .04 .175 .04 .175 .069 .215 .069 .215 .141 .175 .141 .175 .239 .125 .239 .125 .141 .085 .141|-
cross valves-threaded c2-run H@grey-cast-iron|.315 .445 .141 -.2549 .141 -.2251 .1199 -.204 .0901 -.204 .069 -.2251 .069 -.2549 .0901 -.276 .1199 -.276|-|-|-
slab valves-threaded c2-chest D@grey-cast-iron|.04 .189 .421 -.257 .421 -.223 .397 -.199 .363 -.199 .339 -.223 .339 -.257 .363 -.281 .397 -.281|-|-|-
cross valves-threaded c2-hemp-rear O@grey-cast-iron|.319 .339 .154 -.2603 .154 -.2197 .1253 -.191 .0847 -.191 .056 -.2197 .056 -.2603 .0847 -.289 .099 -.289 .117 -.327 .127 -.328 .141 -.2733|-|-|-
cross valves-threaded c2-hemp-front O@grey-cast-iron|.421 .441 .154 -.2603 .154 -.2197 .136 -.2017 .112 -.141 .102 -.144 .093 -.191 .0847 -.191 .056 -.2197 .056 -.2603 .0847 -.289 .1253 -.289|-|-|-
facet valves-threaded c2-yoke L@plated-steel|-.2462 -.2337 .342 .189 .418 .189 .418 .239 .4055 .239 .4055 .2015 .3545 .2015 .3545 .239 .342 .239|-|-|-
facet valves-threaded c2-housing O@actuator-abs|-.29 -.19 .318 .249 .328 .239 .432 .239 .442 .249 .442 .339 .422 .359 .328 .359 .318 .349|-.29 -.19 .318 .239 .442 .239 .442 .329 .412 .359 .333 .359 .318 .344|-.29 -.19 .318 .239 .442 .239 .442 .319 .402 .359 .318 .359|-
facet valves-threaded c2-lever D@plated-steel|-.228 -.212 .368 .359 .438 .359 .438 .367 .434 .371 .368 .371|-.232 -.207 .368 .359 .438 .359 .438 .374 .368 .374|-|-
cross valves-threaded c2-cable M@pvc-cable|.391 .409 .279 -.29 .237 -.375 .255 -.375 .297 -.29|-|-|-
facet valves-threaded c2-body H@grey-cast-iron|-|-.276 -.204 .315 .069 .351 .069 .351 .04 .409 .04 .409 .069 .445 .069 .445 .141 .4 .141 .4 .239 .36 .239 .36 .141 .315 .141|-.276 -.204 .315 .069 .355 .069 .355 .04 .405 .04 .405 .069 .445 .069 .445 .141 .405 .141 .405 .239 .355 .239 .355 .141 .315 .141|-
cross valves-threaded c3-run H@grey-cast-iron|.545 .695 .159 -.2582 .159 -.2218 .1332 -.196 .0968 -.196 .071 -.2218 .071 -.2582 .0968 -.284 .1332 -.284|-|-|-
slab valves-threaded c3-chest D@grey-cast-iron|.04 .211 .671 -.2611 .671 -.2189 .6411 -.189 .5989 -.189 .569 -.2189 .569 -.2611 .5989 -.291 .6411 -.291|-|-|-
cross valves-threaded c3-hemp-rear O@grey-cast-iron|.549 .569 .172 -.2636 .172 -.2164 .154 -.1984 .134 -.144 .124 -.146 .107 -.183 .0914 -.183 .058 -.2164 .058 -.2636 .0914 -.297 .1386 -.297|-|-|-
cross valves-threaded c3-hemp-front O@grey-cast-iron|.671 .691 .172 -.2636 .172 -.2164 .1386 -.183 .0914 -.183 .058 -.2164 .058 -.2636 .0914 -.297 .1 -.297 .11 -.336 .12 -.338 .15 -.2856|-|-|-
facet valves-threaded c3-yoke L@plated-steel|-.2462 -.2337 .582 .211 .658 .211 .658 .261 .6455 .261 .6455 .2235 .5945 .2235 .5945 .261 .582 .261|-|-|-
facet valves-threaded c3-housing O@actuator-abs|-.29 -.19 .558 .271 .568 .261 .672 .261 .682 .271 .682 .361 .662 .381 .568 .381 .558 .371|-.29 -.19 .558 .261 .682 .261 .682 .351 .652 .381 .573 .381 .558 .366|-.29 -.19 .558 .261 .682 .261 .682 .341 .642 .381 .558 .381|-
facet valves-threaded c3-lever D@plated-steel|-.228 -.212 .608 .381 .678 .381 .678 .389 .674 .393 .608 .393|-.232 -.207 .608 .381 .678 .381 .678 .396 .608 .396|-|-
cross valves-threaded c3-cable M@pvc-cable|.631 .649 .301 -.29 .259 -.375 .277 -.375 .319 -.29|-|-|-
facet valves-threaded c3-body H@grey-cast-iron|-|-.284 -.196 .545 .071 .585 .071 .585 .04 .655 .04 .655 .071 .695 .071 .695 .159 .64 .159 .64 .261 .6 .261 .6 .159 .545 .159|-.284 -.196 .545 .071 .595 .071 .595 .04 .645 .04 .645 .071 .695 .071 .695 .159 .645 .159 .645 .261 .595 .261 .595 .159 .545 .159|-
cross valves-threaded c4-run H@grey-cast-iron|.795 .945 .159 -.2582 .159 -.2218 .1332 -.196 .0968 -.196 .071 -.2218 .071 -.2582 .0968 -.284 .1332 -.284|-|-|-
slab valves-threaded c4-chest D@grey-cast-iron|.04 .211 .921 -.2611 .921 -.2189 .8911 -.189 .8489 -.189 .819 -.2189 .819 -.2611 .8489 -.291 .8911 -.291|-|-|-
cross valves-threaded c4-hemp-rear O@grey-cast-iron|.799 .819 .172 -.2636 .172 -.2164 .1386 -.183 .0914 -.183 .058 -.2164 .058 -.2636 .0914 -.297 .108 -.297 .127 -.333 .137 -.334 .155 -.2806|-|-|-
cross valves-threaded c4-hemp-front O@grey-cast-iron|.921 .941 .172 -.2636 .172 -.2164 .152 -.1964 .122 -.139 .112 -.142 .102 -.183 .0914 -.183 .058 -.2164 .058 -.2636 .0914 -.297 .1386 -.297|-|-|-
facet valves-threaded c4-yoke L@plated-steel|-.2462 -.2337 .832 .211 .908 .211 .908 .261 .8955 .261 .8955 .2235 .8445 .2235 .8445 .261 .832 .261|-|-|-
facet valves-threaded c4-housing O@actuator-abs|-.29 -.19 .808 .271 .818 .261 .922 .261 .932 .271 .932 .361 .912 .381 .818 .381 .808 .371|-.29 -.19 .808 .261 .932 .261 .932 .351 .902 .381 .823 .381 .808 .366|-.29 -.19 .808 .261 .932 .261 .932 .341 .892 .381 .808 .381|-
facet valves-threaded c4-lever D@plated-steel|-.228 -.212 .858 .381 .928 .381 .928 .389 .924 .393 .858 .393|-.232 -.207 .858 .381 .928 .381 .928 .396 .858 .396|-|-
cross valves-threaded c4-cable M@pvc-cable|.881 .899 .301 -.29 .259 -.375 .277 -.375 .319 -.29|-|-|-
facet valves-threaded c4-body H@grey-cast-iron|-|-.284 -.196 .795 .071 .835 .071 .835 .04 .905 .04 .905 .071 .945 .071 .945 .159 .89 .159 .89 .261 .85 .261 .85 .159 .795 .159|-.284 -.196 .795 .071 .845 .071 .845 .04 .895 .04 .895 .071 .945 .071 .945 .159 .895 .159 .895 .261 .845 .261 .845 .159 .795 .159|-
cross valves-flanged f1-run H@grey-cast-iron|.045 .275 .1805 -.0157 .1805 .0157 .1582 .038 .1268 .038 .1045 .0157 .1045 -.0157 .1268 -.038 .1582 -.038|-|-|-
cross valves-flanged f1-flange-rear D@grey-cast-iron|.045 .065 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|.04 .065 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|.045 .095 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|-
cross valves-flanged f1-flange-front D@grey-cast-iron|.255 .275 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|.255 .28 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|.225 .275 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|-
cross valves-flanged f1-rust C@grey-cast-iron|.035 .045 .1975 -.0228 .1975 .0228 .1653 .055 .1197 .055 .0875 .0228 .0875 -.0228 .1197 -.055 .1653 -.055|-|-|-
slab valves-flanged f1-chest L@grey-cast-iron|.09 .21 .216 -.0232 .216 .0232 .1832 .056 .1368 .056 .104 .0232 .104 -.0232 .1368 -.056 .1832 -.056|-|-|-
facet valves-flanged f1-yoke D@plated-steel|-.0063 .0063 .122 .21 .198 .21 .198 .3025 .1855 .3025 .1855 .2225 .1345 .2225 .1345 .3025 .122 .3025|-|-|-
facet valves-flanged f1-housing O@actuator-abs|-.05 .05 .098 .3125 .108 .3025 .212 .3025 .222 .3125 .222 .4025 .202 .4225 .108 .4225 .098 .4125|-.05 .05 .098 .3025 .222 .3025 .222 .3925 .192 .4225 .113 .4225 .098 .4075|-.05 .05 .098 .3025 .222 .3025 .222 .3825 .182 .4225 .098 .4225|-
facet valves-flanged f1-lever D@plated-steel|.012 .028 .148 .4225 .218 .4225 .218 .4305 .214 .4345 .148 .4345|.008 .033 .148 .4225 .218 .4225 .218 .4375 .148 .4375|-|-
facet valves-flanged f1-cable M@pvc-cable|-.029 -.011 .222 .3425 .307 .3005 .307 .3185 .222 .3605|-|-|-
facet valves-flanged f1-body H@grey-cast-iron|-|-.05 .05 .065 .1045 .255 .1045 .255 .1805 .216 .1805 .216 .22 .185 .25 .185 .3025 .135 .3025 .135 .25 .104 .22 .104 .1805 .065 .1805|-.05 .05 .095 .1025 .225 .1025 .225 .1825 .19 .2225 .19 .3025 .13 .3025 .13 .2225 .095 .1825|-
cross valves-flanged f2-run H@grey-cast-iron|.345 .575 .1805 -.0157 .1805 .0157 .1582 .038 .1268 .038 .1045 .0157 .1045 -.0157 .1268 -.038 .1582 -.038|-|-|-
cross valves-flanged f2-flange-rear D@grey-cast-iron|.345 .365 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|.34 .365 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|.345 .395 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|-
cross valves-flanged f2-flange-front D@grey-cast-iron|.555 .575 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|.555 .58 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|.525 .575 .225 -.0342 .225 .0342 .1767 .0825 .1083 .0825 .06 .0342 .06 -.0342 .1083 -.0825 .1767 -.0825|-
cross valves-flanged f2-rust C@grey-cast-iron|.575 .585 .1975 -.0228 .1975 .0228 .1653 .055 .1197 .055 .0875 .0228 .0875 -.0228 .1197 -.055 .1653 -.055|-|-|-
slab valves-flanged f2-chest L@grey-cast-iron|.09 .21 .516 -.0232 .516 .0232 .4832 .056 .4368 .056 .404 .0232 .404 -.0232 .4368 -.056 .4832 -.056|-|-|-
facet valves-flanged f2-yoke D@plated-steel|-.0063 .0063 .422 .21 .498 .21 .498 .3025 .4855 .3025 .4855 .2225 .4345 .2225 .4345 .3025 .422 .3025|-|-|-
facet valves-flanged f2-housing O@actuator-abs|-.05 .05 .398 .3125 .408 .3025 .512 .3025 .522 .3125 .522 .4025 .502 .4225 .408 .4225 .398 .4125|-.05 .05 .398 .3025 .522 .3025 .522 .3925 .492 .4225 .413 .4225 .398 .4075|-.05 .05 .398 .3025 .522 .3025 .522 .3825 .482 .4225 .398 .4225|-
facet valves-flanged f2-lever D@plated-steel|.012 .028 .448 .4225 .518 .4225 .518 .4305 .514 .4345 .448 .4345|.008 .033 .448 .4225 .518 .4225 .518 .4375 .448 .4375|-|-
facet valves-flanged f2-cable M@pvc-cable|-.029 -.011 .522 .3425 .607 .3005 .607 .3185 .522 .3605|-|-|-
facet valves-flanged f2-body H@grey-cast-iron|-|-.05 .05 .365 .1045 .555 .1045 .555 .1805 .516 .1805 .516 .22 .485 .25 .485 .3025 .435 .3025 .435 .25 .404 .22 .404 .1805 .365 .1805|-.05 .05 .395 .1025 .525 .1025 .525 .1825 .49 .2225 .49 .3025 .43 .3025 .43 .2225 .395 .1825|-
cross hero hero-run L@valve-bronze|-.06 .06 .063 -.0137 .063 .0137 .0437 .033 .0163 .033 -.003 .0137 -.003 -.0137 .0163 -.033 .0437 -.033|-|-|-
slab hero hero-chest H@valve-bronze|-.03 .108 .038 -.0157 .038 .0157 .0157 .038 -.0157 .038 -.038 .0157 -.038 -.0157 -.0157 -.038 .0157 -.038|-|-|-
cross hero hero-hemp-rear O@valve-bronze|-.058 -.038 .076 -.0191 .076 .0191 .061 .0341 .05 .085 .04 .082 .026 .046 .0109 .046 -.016 .0191 -.016 -.0191 .0109 -.046 .0491 -.046|-|-|-
cross hero hero-hemp-front O@valve-bronze|.038 .058 .076 -.0191 .076 .0191 .0491 .046 .0109 .046 -.016 .0191 -.016 -.0191 .0109 -.046 .019 -.046 .031 -.083 .041 -.085 .059 -.0361|-|-|-
facet hero hero-yoke D@plated-steel|-.0063 .0063 -.038 .108 .038 .108 .038 .158 .0255 .158 .0255 .1205 -.0255 .1205 -.0255 .158 -.038 .158|-|-|-
facet hero hero-housing C@actuator-abs|-.04 .04 -.05 .168 -.04 .158 .04 .158 .05 .168 .05 .233 .03 .253 -.04 .253 -.05 .243|-.04 .04 -.05 .158 .05 .158 .05 .223 .02 .253 -.035 .253 -.05 .238|-.04 .04 -.05 .158 .05 .158 .05 .213 .01 .253 -.05 .253|-.0625 .0625 -.0625 .158 .0625 .158 .0625 .213 .0225 .253 -.0625 .253
facet hero hero-lever D@plated-steel|.012 .028 -.012 .253 .058 .253 .058 .261 .054 .265 -.012 .265|.008 .033 -.012 .253 .058 .253 .058 .268 -.012 .268|-|-
cross hero hero-cable M@pvc-cable|.011 .029 .1855 .04 .1435 .125 .1615 .125 .2035 .04|.008 .033 .18 .04 .13 .125 .155 .125 .205 .04|-|-
facet hero hero-body L@valve-bronze|-|-.033 .033 -.06 -.003 -.026 -.003 -.026 -.03 .026 -.03 .026 -.003 .06 -.003 .06 .063 .03 .063 .03 .08 .02 .09 -.02 .09 -.03 .08 -.03 .063 -.06 .063|-.033 .033 -.06 -.003 -.025 -.003 -.025 -.03 .025 -.03 .025 -.003 .06 -.003 .06 .063 .025 .063 .025 .083 -.025 .083 -.025 .063 -.06 .063|-.0625 .0625 -.0625 -.03 .0625 -.03 .0625 .085 -.0625 .085
facet hero-stem hero-stem C@plated-steel|-.0063 .0063 -.0063 -.02 .0063 -.02 .0063 .012 .0125 .017 .0125 .027 .0063 .032 .0063 .05 -.0063 .05 -.0063 .032 -.0125 .027 -.0125 .017 -.0063 .012|-.0125 .0125 -.0125 -.018 .0125 -.018 .0125 .008 .025 .015 .025 .033 .0125 .04 .0125 .05 -.0125 .05 -.0125 .04 -.025 .033 -.025 .015 -.0125 .008|-.025 .025 -.025 -.025 .025 -.025 .025 .05 -.025 .05|-.04 .04 -.04 -.023 .04 -.023 .04 .05 -.04 .05
facet valves-threaded row-a O@actuator-abs|-|-|-|.2 .28 .09 .07 .59 .07 .59 .323 .49 .323 .44 .3075 .09 .3075
facet valves-threaded row-c O@actuator-abs|-|-|-|-.29 -.19 .088 .07 .932 .07 .932 .381 .558 .381 .52 .359 .088 .359
facet valves-flanged flanged-pair O@actuator-abs|-|-|-|-.07 .07 .045 .07 .575 .07 .575 .4225 .098 .4225 .045 .37
turn stub-hot stub-hot-pipe D@pipe-steel|1 0 .0212 .3 .0212|1 0 .0212 .3 .0212|-|-
turn stub-hot stub-hot-shell O@mineral-wool-shell|1 .03 .0412 .04 .0512 .14 .0512 .152 .0412 .164 .0512 .26 .0512 .27 .0412|1 .03 .0512 .14 .0512 .16 .039 .18 .0512 .27 .0512|1 0 .0512 .3 .0512|1 0 .06 .3 .06
turn stub-mixed stub-mixed-pipe D@pipe-steel|1 0 .0212 .3 .0212|1 0 .0212 .3 .0212|-|-
turn stub-mixed stub-mixed-shell O@mineral-wool-shell|1 .03 .0412 .04 .0512 .26 .0512 .27 .0412|1 .03 .0512 .27 .0512|1 0 .0512 .3 .0512|1 0 .06 .3 .06
slab stub-cool stub-cool-pipe D@pipe-steel|0 .3 .0212 -.0088 .0212 .0088 .0088 .0212 -.0088 .0212 -.0212 .0088 -.0212 -.0088 -.0088 -.0212 .0088 -.0212|0 .3 .0212 -.0088 .0212 .0088 .0088 .0212 -.0088 .0212 -.0212 .0088 -.0212 -.0088 -.0088 -.0212 .0088 -.0212|-|-
slab stub-cool stub-cool-shell O@mineral-wool-shell|.03 .27 .0512 -.0212 .0512 .008 .008 .0512 -.0212 .0512 -.0512 .0212 -.0512 -.0212 -.0212 -.0512 .0212 -.0512|.03 .27 .0512 -.0212 .0512 0 0 .0512 -.0212 .0512 -.0512 .0212 -.0512 -.0212 -.0212 -.0512 .0212 -.0512|0 .3 .0512 -.0212 .0512 .0212 .0212 .0512 -.0212 .0512 -.0512 .0212 -.0512 -.0212 -.0212 -.0512 .0212 -.0512|0 .3 .06 -.0249 .06 .0249 .0249 .06 -.0249 .06 -.06 .0249 -.06 -.0249 -.0249 -.06 .0249 -.06
""")
s.finish(
    ["A low open crate of navy slats on a deep pallet, overtopped by a crowd of pale actuator boxes of two sizes with dark levers; the valve that leaves the crate carries the only cyan box and a cyan stem that slides in its yoke, and every cut cable hangs as a magenta tick.",
     "Eine niedrige offene Kiste aus marineblauen Latten auf einer dunklen Palette, überragt von einer Schar heller Antriebskästen in zwei Größen mit dunklen Hebeln; das Ventil, das die Kiste verlässt, trägt den einzigen cyanfarbenen Kasten und eine cyanfarbene Spindel, die in ihrem Joch gleitet, und jedes gekappte Kabel hängt als magentafarbener Strich.",
     "Pallet 1.20 x 0.80 x 0.144 m, crate rim 0.30 m above it, rows of valves at z = +0.24, 0 and -0.24 m; the tall actuators stand 0.06 to 0.12 m above the rim, the flanges are octagons of 165 mm.",
     "Palette 1,20 x 0,80 x 0,144 m, Kistenrand 0,30 m darüber, Ventilreihen bei z = +0,24, 0 und -0,24 m; die hohen Antriebe stehen 0,06 bis 0,12 m über dem Rand, die Flansche sind Achtecke von 165 mm."],
    [["Every valve is built from six plates: an octagonal run, an octagonal chest, a U-shaped yoke of 12.5 mm, a chamfered actuator box, a wedge lever and the cut cable widened to 12.5 mm; every threaded end wears its hemp as a pale faceted wrap of 20 mm with one loose shard that reaches out past the actuator box; the pallet is three comb runners under one deck, the wood wool one tufted plate, the split slat end a notch, the chalk lot number a pale strip on the outer face of the top slat, the dented foil a groove in the lying shell and a flattened corner of the standing one.",
      "Jedes Ventil ist aus sechs Platten gebaut: achteckiger Durchgang, achteckiges Gehäuse, U-förmiges Joch von 12,5 mm, gefaster Antriebskasten, Keilhebel und das auf 12,5 mm verbreiterte gekappte Kabel; jedes Gewindeende trägt seinen Hanf als hellen facettierten Wickel von 20 mm mit einem losen Splitter, der über den Antriebskasten hinausragt; die Palette sind drei Kammkufen unter einem Deck, die Holzwolle eine Platte mit Büscheln, das gespaltene Lattenende eine Kerbe, die Kreide-Losnummer ein heller Streifen auf der Außenseite der obersten Latte, die verbeulte Folie eine Rille in der liegenden Schale und eine abgeflachte Ecke der stehenden.",
      "Stems of the nine stored valves, thread turns, single hemp fibres, nail heads, grain, type plates, cover screws and seams; rust only on the two outer flange faces.",
      "Spindeln der neun gelagerten Ventile, Gewindegänge, einzelne Hanffasern, Nagelköpfe, Maserung, Typenschilder, Deckelschrauben und Fugen; Rost nur auf den beiden äußeren Flanschflächen."],
     ["Run, chest and neck of each valve are one T-shaped plate, slats and posts are 25 and 50 mm, the levers 20 mm high, the wool has four broad tufts; the lifted valve keeps its stem as a bar of 25 mm with the coupling and its cable of 25 mm.",
      "Durchgang, Gehäuse und Hals jedes Ventils sind eine T-förmige Platte, Latten und Pfosten messen 25 und 50 mm, die Hebel sind 20 mm hoch, die Holzwolle hat vier breite Büschel; das gehobene Ventil behält seine Spindel als Stab von 25 mm mit Kupplung und sein Kabel von 25 mm.",
      "Yokes, the hemp on the threads, the cables of the nine stored valves, the rust plates, the chalk number and the chamfered shell ends.",
      "Joche, der Hanf an den Gewinden, die Kabel der neun gelagerten Ventile, die Rostplatten, die Kreidenummer und die gefasten Schalenenden."],
     ["Each wall is one comb of 50 mm with its spine at one end, so the four walls close as a pinwheel with one gap of 50 mm; the pallet is one deck on three feet, a valve is a T plate of 50 mm under a box whose front chamfer stands for the lever, the flanges are 50 mm octagons, the stem is a 50 mm bar.",
      "Jede Wand ist ein Kamm von 50 mm mit dem Rücken an einem Ende, so schließen die vier Wände als Windrad mit einer Fuge von 50 mm; die Palette ist ein Deck auf drei Füßen, ein Ventil eine T-Platte von 50 mm unter einem Kasten, dessen vordere Fase für den Hebel steht, die Flansche sind Achtecke von 50 mm, die Spindel ein Stab von 50 mm.",
      "Posts, the second slat gap, levers, all cables, bare pipe ends, the split slat end and the dents.",
      "Pfosten, die zweite Lattenfuge, Hebel, alle Kabel, blanke Rohrenden, das gespaltene Lattenende und die Dellen."],
     ["The crate is two L-shaped walls of 100 mm round the wool, each row of valves one pale block with a stepped top, the lifted valve a body, a stem band and the cyan box widened to 125 mm, the shells octagons of 120 mm, the pallet one slab with chamfered feet.",
      "Die Kiste besteht aus zwei L-förmigen Wänden von 100 mm um die Holzwolle, jede Ventilreihe ist ein heller Block mit gestufter Oberkante, das gehobene Ventil ein Körper, ein Spindelband und der auf 125 mm verbreiterte cyanfarbene Kasten, die Schalen Achtecke von 120 mm, die Palette eine Platte mit gefasten Füßen.",
      "Slat gaps, the crate floor, single valves and their bodies, flanges, levers, cables and every trace but the yellowed boxes.",
      "Lattenfugen, der Kistenboden, einzelne Ventile und ihre Körper, Flansche, Hebel, Kabel und jede Spur außer den vergilbten Kästen."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
