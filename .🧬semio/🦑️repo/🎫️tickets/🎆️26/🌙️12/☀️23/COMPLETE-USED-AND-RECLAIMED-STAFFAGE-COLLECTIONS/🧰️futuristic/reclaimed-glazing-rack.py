"""🪟 Ten reclaimed insulating units on a navy A-frame: holo and visor panes on edge, magenta straps, the loose tenth unit as a holo field in a cyan rim, the new timber frame lying ready.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-glazing-rack", "rack-steel", "float-glass", "🧱️components")
s.cut("""
sail rack runner-right D|-.625 -.575 .02 0 1.08 0 1.1 .02 1.1 .1 .89 .081 .21 .081 0 .1 0 .02|-.625 -.575 .03 0 1.07 0 1.1 .03 1.1 .1 .89 .081 .21 .081 0 .1 0 .03|-.67 -.6 .04 0 1.06 0 1.1 .04 1.1014 .0991 1.0957 .1639 .9463 .1508 .952 .081 .148 .081 .1537 .1508 .0043 .1639 -.0014 .0991 0 .04|-.685 -.6 .05 0 1.05 0 1.1 .05 1.1022 .0892 1.0957 .1639 .9463 .1508 .9525 .08 .1475 .08 .1537 .1508 .0043 .1639 -.0022 .0892 0 .05
sail rack runner-left D|.575 .625 .02 0 1.08 0 1.1 .02 1.1 .1 .89 .081 .21 .081 0 .1 0 .02|.575 .625 .03 0 1.07 0 1.1 .03 1.1 .1 .89 .081 .21 .081 0 .1 0 .03|.6 .67 .04 0 1.06 0 1.1 .04 1.1014 .0991 1.0957 .1639 .9463 .1508 .952 .081 .148 .081 .1537 .1508 .0043 .1639 -.0014 .0991 0 .04|.6 .685 .05 0 1.05 0 1.1 .05 1.1022 .0892 1.0957 .1639 .9463 .1508 .9525 .08 .1475 .08 .1537 .1508 .0043 .1639 -.0022 .0892 0 .05
sail rack post-right-front H|-.625 -.575 .952 .086 .7894 1.944 .7396 1.9396 .779 1.489 .793 1.475 .7957 1.445 .784 1.432 .8891 .23 .84 .081|-|-|-
sail rack post-right-back H|-.625 -.575 .26 .081 .2109 .23 .3604 1.9396 .3106 1.944 .148 .086|-.625 -.575 .2935 1.92 .1331 .0874 .1979 .0817 .3482 1.8|-.67 -.6 .2925 1.909 .133 .087 .2028 .081 .3558 1.8294|-.685 -.6 .2957 1.9453 .133 .087 .2078 .08 .3547 1.759
sail rack post-left-front H|.575 .625 .952 .086 .7894 1.944 .7396 1.9396 .8891 .23 .84 .081|-|-|-
sail rack post-left-back H|.575 .625 .26 .081 .2109 .23 .3604 1.9396 .3106 1.944 .148 .086|.575 .625 .2935 1.92 .1331 .0874 .1979 .0817 .3482 1.8|.6 .67 .2925 1.909 .133 .087 .2028 .081 .3558 1.8294|.6 .685 .2957 1.9453 .133 .087 .2078 .08 .3547 1.759
sail rack portal-right H|-|-.625 -.575 .9669 .0874 .8065 1.92 .7835 1.9435 .3165 1.9435 .2935 1.92 .3482 1.8 .438 1.8898 .662 1.8898 .7518 1.8 .9021 .0817|-.67 -.6 .967 .087 .8075 1.909 .7712 1.9453 .3288 1.9453 .2925 1.909 .3558 1.8294 .3958 1.8694 .7042 1.8694 .7442 1.8294 .8972 .081|-.685 -.6 .967 .087 .8043 1.9453 .2957 1.9453 .3547 1.759 .4547 1.859 .6453 1.859 .7453 1.759 .8922 .08
sail rack portal-left H|-|.575 .625 .9669 .0874 .8065 1.92 .7835 1.9435 .3165 1.9435 .2935 1.92 .3482 1.8 .438 1.8898 .662 1.8898 .7518 1.8 .9021 .0817|.6 .67 .967 .087 .8075 1.909 .7712 1.9453 .3288 1.9453 .2925 1.909 .3558 1.8294 .3958 1.8694 .7042 1.8694 .7442 1.8294 .8972 .081|.6 .685 .967 .087 .8043 1.9453 .2957 1.9453 .3547 1.759 .4547 1.859 .6453 1.859 .7453 1.759 .8922 .08
sail rack pad-right-front D@epdm-rubber|-.622 -.578 .96 .166 .8056 1.931 .7894 1.944 .9463 .151|-|-|-
sail rack pad-right-back D@epdm-rubber|-.622 -.578 .14 .166 .1537 .151 .3106 1.944 .2944 1.931|-|-|-
sail rack pad-left-front D@epdm-rubber|.578 .622 .96 .166 .8056 1.931 .7894 1.944 .9463 .151|-|-|-
sail rack pad-left-back D@epdm-rubber|.578 .622 .14 .166 .1537 .151 .3106 1.944 .2944 1.931|-|-|-
sail rack tie-right L|-.625 -.575 .2759 .973 .346 1.043 .754 1.043 .8241 .973 .8137 1.093 .2863 1.093|-.625 -.575 .2776 .993 .3176 1.033 .7824 1.033 .8224 .993 .8137 1.093 .2863 1.093|-|-
sail rack tie-left L|.575 .625 .2759 .973 .346 1.043 .754 1.043 .8241 .973 .8137 1.093 .2863 1.093|.575 .625 .2776 .993 .3176 1.033 .7824 1.033 .8224 .993 .8137 1.093 .2863 1.093|-|-
sail rack head-right L|-.625 -.575 .3482 1.8 .438 1.89 .662 1.89 .7518 1.8 .7396 1.9396 .3604 1.9396|-|-|-
sail rack head-left L|.575 .625 .3482 1.8 .438 1.89 .662 1.89 .7518 1.8 .7396 1.9396 .3604 1.9396|-|-|-
sail rack top-tube H|-.575 .575 .5396 1.8897 .5604 1.8897 .575 1.9043 .575 1.9251 .5604 1.9397 .5396 1.9397 .525 1.9251 .525 1.9043|-.575 .575 .5376 1.8835 .5624 1.8835 .58 1.9011 .58 1.9259 .5624 1.9435 .5376 1.9435 .52 1.9259 .52 1.9011|-.6 .6 .5355 1.8753 .5645 1.8753 .585 1.8958 .585 1.9248 .5645 1.9453 .5355 1.9453 .515 1.9248 .515 1.8958|-
sail rack base-tube H|-.575 .575 .5376 0 .5624 0 .58 .0176 .58 .0424 .5624 .06 .5376 .06 .52 .0424 .52 .0176|-.575 .575 .5355 0 .5645 0 .585 .0205 .585 .0495 .5645 .07 .5355 .07 .515 .0495 .515 .0205|-.6 .6 .5334 0 .5666 0 .59 .0234 .59 .0566 .5666 .08 .5334 .08 .51 .0566 .51 .0234|-.6 .6 .5293 0 .5707 0 .6 .0293 .6 .0707 .5707 .1 .5293 .1 .5 .0707 .5 .0293
sail rack seat-front L|-.625 .625 .952 .0861 1.0814 .0974 1.0995 .119 1.097 .1489 .9476 .1359|-.625 .625 .952 .0861 1.0754 .0969 1.0999 .118 1.0957 .1639 .9463 .1508|-.6 .6 .952 .0861 1.0614 .0957 1.0983 .1325 1.0957 .1639 .9463 .1508|-.6 .6 .9528 .0761 1.0623 .0857 1.0988 .1282 1.0957 .1639 .9463 .1508
sail rack seat-back L|-.625 .625 .148 .0861 .1524 .1359 .003 .1489 .0005 .119 .0186 .0974|-.625 .625 .148 .0861 .1537 .1508 .0043 .1639 .0001 .118 .0246 .0969|-.6 .6 .148 .0861 .1537 .1508 .0043 .1639 .0017 .1325 .0386 .0957|-.6 .6 .1472 .0761 .1537 .1508 .0043 .1639 .0012 .1282 .0377 .0857
sail rack seat-pad-front D@epdm-rubber|-.62 .62 1.097 .1489 1.0957 .158 1.09 .1634 .9612 .1521 .9625 .1372|-|-|-
sail rack seat-pad-back D@epdm-rubber|-.62 .62 .003 .1489 .1375 .1372 .1388 .1521 .01 .1634 .0043 .158|-|-|-
sail rack rail-front-low L|-.575 .575 .8747 .6264 .9194 .6303 .9159 .6701 .8711 .6662 .8618 .656 .8638 .634|-.575 .575 .869 .6259 .9194 .6303 .9159 .6701 .8655 .6657 .852 .65 .854 .639|-|-
sail rack rail-front-high L|-.575 .575 .7875 1.6226 .8322 1.6265 .8287 1.6663 .7839 1.6624 .7746 1.6522 .7766 1.6302|-.575 .575 .7818 1.6221 .8322 1.6265 .8287 1.6663 .7783 1.6619 .7648 1.6462 .7668 1.6352|-|-
sail rack rail-back-low L|-.575 .575 .2253 .6264 .2362 .634 .2382 .656 .2289 .6662 .1841 .6701 .1806 .6303|-.575 .575 .231 .6259 .246 .639 .248 .65 .2345 .6657 .1841 .6701 .1806 .6303|-|-
sail rack rail-back-high L|-.575 .575 .3125 1.6226 .3234 1.6302 .3254 1.6522 .3161 1.6624 .2713 1.6663 .2678 1.6265|-.575 .575 .3182 1.6221 .3332 1.6352 .3352 1.6462 .3217 1.6619 .2713 1.6663 .2678 1.6265|-|-
sail rack rust-toe C@rack-steel|-.633 -.625 .985 .045 1 .02 1.07 .02 1.09 .04 1.09 .075 1.02 .075|-.64 -.625 .92 .05 .95 .02 1.06 .02 1.08 .04 1.08 .08 .95 .08|-|-
sail rack rust-tie O@rack-steel|-.631 -.625 .59 1.052 .67 1.052 .702 1.084 .622 1.084|-|-|-
slab pack-front unit-f1 O|-.024 0 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-front unit-f2 V|-.05 -.026 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-front unit-f3 O|-.076 -.052 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-front unit-f4 V|-.102 -.078 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-front pair-f1 O|-|-.05 0 0 -.565 .035 -.6 1.965 -.6 2 -.565 2 .565 1.965 .6 .035 .6 0 .565|-.05 0 0 -.55 .05 -.6 1.95 -.6 2 -.55 2 .55 1.95 .6 .05 .6 0 .55|-
slab pack-front pair-f2 V|-|-.102 -.052 0 -.565 .035 -.6 1.965 -.6 2 -.565 2 .565 1.965 .6 .035 .6 0 .565|-.102 -.05 0 -.55 .05 -.6 1.95 -.6 2 -.55 2 .55 1.95 .6 .05 .6 0 .55|-
slab pack-front stack-front V|-|-|-|-.06 0 0 -.5 .1 -.6 1.9 -.6 2 -.5 2 .5 1.9 .6 .1 .6 0 .5
slab pack-back unit-b1 O|0 .024 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-back unit-b2 V|.026 .05 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-back unit-b3 O|.052 .076 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-back unit-b4 V|.078 .102 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-back unit-b5 O|.104 .128 0 -.575 .025 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575|-|-|-
slab pack-back pair-b1 O|-|0 .05 0 -.565 .035 -.6 1.965 -.6 2 -.565 2 .565 1.965 .6 .035 .6 0 .565|-|-
slab pack-back pair-b2 V|-|.052 .1 0 -.565 .035 -.6 1.965 -.6 2 -.565 2 .565 1.965 .6 .035 .6 0 .565|0 .064 0 -.55 .05 -.6 1.95 -.6 2 -.55 2 .55 1.95 .6 .05 .6 0 .55|-
slab pack-back single-b3 O|-|.102 .128 0 -.565 .035 -.6 1.965 -.6 2 -.565 2 .565 1.965 .6 .035 .6 0 .565|.064 .128 0 -.55 .05 -.6 1.95 -.6 2 -.55 2 .55 1.95 .6 .05 .6 0 .55|-
slab pack-back stack-back O|-|-|-|0 .128 0 -.5 .1 -.6 1.9 -.6 2 -.5 2 .5 1.9 .6 .1 .6 0 .5
cross strap-front strap-front-low M@strap-polyester|.725 .775 .079 -.625 .068 -.636 -.069 -.636 -.105 -.6 -.105 .6 -.069 .636 .068 .636 .079 .625 -.064 .625 -.092 .597 -.092 -.597 -.064 -.625|.72 .78 .08 -.625 .065 -.64 -.065 -.64 -.105 -.6 -.105 .6 -.065 .64 .065 .64 .08 .625 -.059 .625 -.085 .599 -.085 -.599 -.059 -.625|.71 .79 .095 -.001 .095 -.66 .065 -.69 -.02 -.69 -.105 -.605 -.105 .605 -.02 .69 .065 .69 .095 .66 .095 .001 .065 .001 .065 .67 -.012 .67 -.075 .607 -.075 -.607 -.012 -.67 .065 -.67 .065 -.001|-
cross strap-front strap-run-front-low M@strap-polyester|.725 .775 .066 -.625 .079 -.625 .079 .625 .066 .625|.72 .78 .065 -.625 .08 -.625 .08 .625 .065 .625|-|-
cross strap-front strap-front-high M@strap-polyester|1.425 1.475 .079 -.625 .068 -.636 -.069 -.636 -.105 -.6 -.105 .6 -.069 .636 .068 .636 .079 .625 -.064 .625 -.092 .597 -.092 -.597 -.064 -.625|1.42 1.48 .08 -.625 .065 -.64 -.065 -.64 -.105 -.6 -.105 .6 -.065 .64 .065 .64 .08 .625 -.059 .625 -.085 .599 -.085 -.599 -.059 -.625|1.41 1.49 .095 -.001 .095 -.66 .065 -.69 -.02 -.69 -.105 -.605 -.105 .605 -.02 .69 .065 .69 .095 .66 .095 .001 .065 .001 .065 .67 -.012 .67 -.075 .607 -.075 -.607 -.012 -.67 .065 -.67 .065 -.001|-
cross strap-front strap-run-front-high M@strap-polyester|1.425 1.475 .066 -.625 .079 -.625 .079 .625 .066 .625|1.42 1.48 .065 -.625 .08 -.625 .08 .625 .065 .625|-|-
cross strap-back strap-back-low M@strap-polyester|.725 .775 -.079 -.625 -.068 -.636 .095 -.636 .131 -.6 .131 .6 .095 .636 -.068 .636 -.079 .625 .09 .625 .118 .597 .118 -.597 .09 -.625|.72 .78 -.08 -.625 -.065 -.64 .091 -.64 .131 -.6 .131 .6 .091 .64 -.065 .64 -.08 .625 .085 .625 .111 .599 .111 -.599 .085 -.625|.71 .79 -.095 -.001 -.095 -.66 -.065 -.69 .046 -.69 .131 -.605 .131 .605 .046 .69 -.065 .69 -.095 .66 -.095 .001 -.065 .001 -.065 .67 .038 .67 .101 .607 .101 -.607 .038 -.67 -.065 -.67 -.065 -.001|-
cross strap-back strap-run-back-low M@strap-polyester|.725 .775 -.079 -.625 -.066 -.625 -.066 .625 -.079 .625|.72 .78 -.08 -.625 -.065 -.625 -.065 .625 -.08 .625|-|-
cross strap-back strap-back-high M@strap-polyester|1.425 1.475 -.079 -.625 -.068 -.636 .095 -.636 .131 -.6 .131 .6 .095 .636 -.068 .636 -.079 .625 .09 .625 .118 .597 .118 -.597 .09 -.625|1.42 1.48 -.08 -.625 -.065 -.64 .091 -.64 .131 -.6 .131 .6 .091 .64 -.065 .64 -.08 .625 .085 .625 .111 .599 .111 -.599 .085 -.625|1.41 1.49 -.095 -.001 -.095 -.66 -.065 -.69 .046 -.69 .131 -.605 .131 .605 .046 .69 -.065 .69 -.095 .66 -.095 .001 -.065 .001 -.065 .67 .038 .67 .101 .607 .101 -.607 .038 -.67 -.065 -.67 -.065 -.001|-
cross strap-back strap-run-back-high M@strap-polyester|1.425 1.475 -.079 -.625 -.066 -.625 -.066 .625 -.079 .625|1.42 1.48 -.08 -.625 -.065 -.625 -.065 .625 -.08 .625|-|-
slab unit rim-low C|-.024 0 0 -.575 .025 -.6 1.96 -.6 1.96 -.56 .04 -.56 .04 .56 0 .56|-.024 0 0 -.565 .035 -.6 1.945 -.6 1.945 -.545 .055 -.545 .055 .545 0 .545|-.034 0 0 -.55 .05 -.6 1.92 -.6 1.92 -.52 .08 -.52 .08 .52 0 .52|-.024 .045 0 -.5 .1 -.6 1.89 -.6 1.89 -.49 .11 -.49 .11 .49 0 .49
slab unit rim-high C|-.024 0 1.96 -.6 1.975 -.6 2 -.575 2 .575 1.975 .6 .025 .6 0 .575 0 .56 1.96 .56|-.024 0 1.945 -.6 1.965 -.6 2 -.565 2 .565 1.965 .6 .035 .6 0 .565 0 .545 1.945 .545|-.034 0 1.92 -.6 1.95 -.6 2 -.55 2 .55 1.95 .6 .05 .6 0 .55 0 .52 1.92 .52|-.024 .045 1.89 -.6 1.9 -.6 2 -.5 2 .5 1.9 .6 .1 .6 0 .5 0 .49 1.89 .49
slab unit pane-low O|-.021 -.003 .04 -.56 .55 -.56 1.67 .56 .04 .56|-.021 -.003 .055 -.545 .5 -.545 1.59 .545 .055 .545|-.028 -.006 .08 -.52 .7 -.52 1.74 .52 .08 .52|-.018 .039 .11 -.49 1.89 -.49 1.89 .49 .11 .49
slab unit pane-sheen V|-.021 -.003 .55 -.56 .86 -.56 1.96 .54 1.96 .56 1.67 .56|-.021 -.003 .5 -.545 .9 -.545 1.945 .5 1.945 .545 1.59 .545|-.028 -.006 .7 -.52 1.92 -.52 1.92 .52 1.74 .52|-
slab unit pane-high O|-.021 -.003 .86 -.56 1.96 -.56 1.96 .54|-.021 -.003 .9 -.545 1.945 -.545 1.945 .5|-|-
slab unit remnant-edge D@sealant-remnant|-.032 -.024 .35 -.6 1.53 -.6 1.55 -.58 1.12 -.58 1.105 -.587 .98 -.587 .965 -.58 .37 -.58|-.032 -.024 .33 -.6 1.57 -.6 1.54 -.57 .36 -.57|-.042 -.034 .3 -.6 1.6 -.6 1.56 -.56 .34 -.56|-
slab unit remnant-top D@sealant-remnant|-.032 -.024 2 -.5 2 .08 1.98 .1 1.98 -.48|-|-|-
slab unit label-trace L|-.0265 -.021 .1 -.5 .16 -.5 .18 -.48 .18 -.38 .12 -.38 .1 -.4|-|-|-
slab unit pad-ghost V|-.0265 -.021 1.03 .2627 1.0673 .3 1.12 .3 1.1573 .2627 1.1573 .21 1.12 .1727 1.0673 .1727 1.03 .21|-|-|-
slab unit scratch L|-.0265 -.021 1.36 -.36 1.375 -.36 1.545 -.19 1.545 -.175|-|-|-
slab frame frame-sill H@frame-timber|0 .068 0 -.65 .03 -.68 .08 -.68 .08 .68 .03 .68 0 .65|-|-|-
slab frame frame-head H@frame-timber|0 .068 2.085 -.68 2.13 -.68 2.16 -.65 2.16 .65 2.13 .68 2.085 .68|-|-|-
slab frame jamb-right L@frame-timber|0 .068 .08 -.68 2.085 -.68 2.085 -.605 .08 -.605|-|-|-
slab frame jamb-left L@frame-timber|0 .068 .08 .605 2.085 .605 2.085 .68 .08 .68|-|-|-
slab frame stop-low D@frame-timber|.046 .066 .08 -.605 2.067 -.605 2.067 -.587 .098 -.587 .098 .587 .08 .587|-|-|-
slab frame stop-high D@frame-timber|.046 .066 2.067 -.605 2.085 -.605 2.085 .605 .08 .605 .08 .587 2.067 .587|-|-|-
slab frame bead-low D@frame-timber|.002 .022 .08 -.605 2.067 -.605 2.067 -.587 .098 -.587 .098 .587 .08 .587|-|-|-
slab frame bead-high D@frame-timber|.002 .022 2.067 -.605 2.085 -.605 2.085 .605 .08 .605 .08 .587 2.067 .587|-|-|-
slab frame frame-low H@frame-timber|-|0 .068 0 -.64 .04 -.68 2.067 -.68 2.067 -.587 .093 -.587 .093 .587 0 .587|0 .068 0 -.62 .06 -.68 2.08 -.68 2.08 -.6 .08 -.6 .08 .6 0 .6|0 .08 0 -.61 .07 -.68 2.075 -.68 2.075 -.595 .085 -.595 .085 .595 0 .595
slab frame frame-high L@frame-timber|-|0 .068 2.067 -.68 2.12 -.68 2.16 -.64 2.16 .64 2.12 .68 .04 .68 0 .64 0 .587 2.067 .587|0 .068 2.08 -.68 2.1 -.68 2.16 -.62 2.16 .62 2.1 .68 .06 .68 0 .62 0 .6 2.08 .6|0 .08 2.075 -.68 2.09 -.68 2.16 -.61 2.16 .61 2.09 .68 .07 .68 0 .61 0 .595 2.075 .595
""")
s.finish(
    ["Ten reclaimed insulating units stand on edge against a navy A-frame: holo and visor panes in turn, held by magenta straps, and the loose tenth unit in front as a holo field inside a cyan rim.",
     "Zehn gebrauchte Isoliergläser stehen hochkant an einem marineblauen A-Bock: Holo- und Visierscheiben im Wechsel, gehalten von Gurten in Magenta, davor das lose zehnte Glas als Holo-Fläche in einem zyanblauen Rand.",
     "The open trapezoid between two posts leaning 5 degrees, five units behind against four in front plus the loose one, two straps a side at fixed heights, the new glazing frame flat on the ground ahead.",
     "Das offene Trapez zwischen zwei um 5 Grad geneigten Pfosten, fünf Gläser hinten gegen vier vorn und das lose, je Seite zwei Gurte in fester Höhe, davor flach am Boden der neue Fensterrahmen."],
    [["Every unit is one plate with 45° corners; posts flare at the foot, ties and heads have haunches, tubes are octagons, rubber is a dark strip under the glass; each strap wraps the glass with chamfered corners and closes behind the posts; the loose pane is cut by a 45° sheen and carries the old sealant as dark strips on the cyan rim, the label trace, one suction mark and one scratch; rust as a cyan toe plate and a holo flake, a chip in one post.",
      "Jedes Glas ist eine Platte mit 45°-Ecken; die Pfosten laufen am Fuss breiter aus, Riegel und Köpfe haben Vouten, Rohre sind Achtecke, der Gummi ist ein dunkler Streifen unter dem Glas; jeder Gurt umfasst das Glas mit gefasten Ecken und schliesst hinter den Pfosten; die lose Scheibe ist von einem 45°-Glanzstreifen geteilt und trägt die alte Dichtmasse als dunkle Streifen auf dem zyanblauen Rand, die Etikettspur, einen Saugerabdruck und einen Kratzer; Rost als zyanblaue Fussplatte und Holo-Schuppe, eine Kerbe in einem Pfosten.",
      "Single panes and cavities, interleaves, ratchets, setting blocks, dirt lines of the old rebate.",
      "Einzelscheiben und Zwischenräume, Zwischenlagen, Ratschen, Verglasungsklötze, Schmutzlinien des alten Falzes."],
     ["Each trestle is a runner, a back post mitred to a front post that carries the head, and a haunched tie; the units stand in pairs, two in front, two and a single one behind; straps 60 mm high; rim 55 mm, sealant one strip of 30 mm; the frame is two interlocking angles with the stop drawn into them; the rusted toe is wider.",
      "Jeder Bock ist eine Kufe, ein hinterer Pfosten, auf Gehrung an den vorderen Pfosten mit Kopf gestossen, und ein Riegel mit Vouten; die Gläser stehen paarweise, vorn zwei, hinten zwei und ein einzelnes; Gurte 60 mm hoch; Rand 55 mm, Dichtmasse ein Streifen von 30 mm; der Rahmen sind zwei verschränkte Winkel mit eingezeichnetem Anschlag; die rostige Fussplatte ist breiter.",
      "Rubber strips, notch, upper sealant strip, label trace, suction mark, scratch, second rust mark.",
      "Gummistreifen, Kerbe, oberer Dichtmassestreifen, Etikettspur, Saugerabdruck, Kratzer, zweite Roststelle."],
     ["The runner takes the ends of the seats, the portal is 70 mm thick with chamfered head and opening, mitred over the back post; two plates of glass a side, the rear ones thicker; straps 80 mm high; the loose unit 34 mm thick with a rim of 80 mm, its pane split once at 45°, the sealant 40 mm wide.",
      "Die Kufe nimmt die Enden der Auflager auf, das Portal ist 70 mm stark mit gefastem Kopf und gefaster Öffnung, über dem hinteren Pfosten auf Gehrung gestossen; je Seite zwei Glasplatten, die hinteren dicker; Gurte 80 mm hoch; das lose Glas 34 mm dick mit 80 mm Rand, die Scheibe einmal unter 45° geteilt, die Dichtmasse 40 mm breit.",
      "Middle ties, rails, rust.",
      "Mittelriegel, Querriegel, Rost."],
     ["One portal of two mitred pieces and one runner a side, 85 mm thick, one block of glass a side with 100 mm corners, the front one thinned for it; the loose unit widened to 69 mm toward the rack, its cyan rim 110 mm wide; frame members 85 mm wide.",
      "Je Seite ein Portal aus zwei auf Gehrung gestossenen Teilen und eine Kufe, 85 mm stark, je Seite ein Glasblock mit 100-mm-Ecken, der vordere dafür dünner; das lose Glas zum Bock hin auf 69 mm verbreitert, sein zyanblauer Rand 110 mm breit; Rahmenhölzer 85 mm breit.",
      "Straps, top tube, single units, sheen, sealant.",
      "Gurte, Kopfrohr, einzelne Gläser, Glanzstreifen, Dichtmasse."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.04})
paint_order(s)
