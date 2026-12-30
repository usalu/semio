"""🌞 Six flat collectors stand on edge in a timber cage like panes in a glazier's rack: navy casings and near-black panes in turn, the harp of risers glowing cyan behind the glass of the two loose ones, a pale fogged field that puts the harp out on the foremost, capped header pipes as cyan nodes along the short sides.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-solar-collector-pallet", "softwood", "copper", "🧱️components")
s.cut("""
sail frame bearer-near D|-.90 -.80 0 .02 .02 0 .84 0 .86 .02 .86 .085 .845 .10 .015 .10 0 .085|-.90 -.80 0 .03 .03 0 .83 0 .86 .03 .86 .08 .84 .10 .02 .10 0 .08|-.91 -.79 0 .04 .04 0 .82 0 .86 .04 .86 .10 0 .10|-
sail frame bearer-mid D|-.05 .05 0 .02 .02 0 .84 0 .86 .02 .86 .085 .845 .10 .015 .10 0 .085|-.05 .05 0 .03 .03 0 .83 0 .86 .03 .86 .08 .84 .10 .02 .10 0 .08|-.06 .06 0 .04 .04 0 .82 0 .86 .04 .86 .10 0 .10|-
sail frame bearer-far D|.80 .90 0 .02 .02 0 .84 0 .86 .02 .86 .085 .845 .10 .015 .10 0 .085|.80 .90 0 .03 .03 0 .83 0 .86 .03 .86 .08 .84 .10 .02 .10 0 .08|.79 .91 0 .04 .04 0 .82 0 .86 .04 .86 .10 0 .10|-
sail frame plinth D|-|-|-|-1.15 1.15 0 .04 .04 0 .82 0 .86 .04 .86 .10 0 .10
cross frame sole-back H|.02 .08 .10 -1.13 .125 -1.13 .14 -1.115 .14 1.115 .125 1.13 .10 1.13|.02 .08 .10 -1.125 .16 -1.125 .16 1.125 .10 1.125|.02 .08 .10 -1.15 .16 -1.15 .16 1.15 .10 1.15|-
cross frame sole-front L|.78 .84 .10 -1.13 .125 -1.13 .14 -1.115 .14 1.115 .125 1.13 .10 1.13|.78 .84 .10 -1.125 .16 -1.125 .16 1.125 .10 1.125|.78 .84 .10 -1.15 .16 -1.15 .16 1.15 .10 1.15|-
sail frame portal-near H|-1.13 -1.07 .02 .14 .02 1.08 .04 1.10 .82 1.10 .84 1.08 .84 .14 .78 .14 .78 .99 .73 1.04 .13 1.04 .08 .99 .08 .14|-1.125 -1.065 .02 .16 .02 1.08 .04 1.10 .82 1.10 .84 1.08 .84 .16 .78 .16 .78 .99 .73 1.04 .13 1.04 .08 .99 .08 .16|-1.15 -1.07 .02 .16 .02 1.07 .05 1.10 .81 1.10 .84 1.07 .84 .16 .76 .16 .76 .95 .69 1.02 .17 1.02 .10 .95 .10 .16|-1.15 -1.06 .02 .10 .02 1.05 .07 1.10 .79 1.10 .84 1.05 .84 .10 .75 .10 .75 .92 .66 1.01 .20 1.01 .11 .92 .11 .10
sail frame portal-far H|1.07 1.13 .02 .14 .02 1.08 .04 1.10 .82 1.10 .84 1.08 .84 .14 .78 .14 .78 .99 .73 1.04 .13 1.04 .08 .99 .08 .14|1.065 1.125 .02 .16 .02 1.08 .04 1.10 .82 1.10 .84 1.08 .84 .16 .78 .16 .78 .99 .73 1.04 .13 1.04 .08 .99 .08 .16|1.07 1.15 .02 .16 .02 1.07 .05 1.10 .81 1.10 .84 1.07 .84 .16 .76 .16 .76 .95 .69 1.02 .17 1.02 .10 .95 .10 .16|1.06 1.15 .02 .10 .02 1.05 .07 1.10 .79 1.10 .84 1.05 .84 .10 .75 .10 .75 .92 .66 1.01 .20 1.01 .11 .92 .11 .10
sail frame brace-near L|-1.15 -1.13 .02 .16 .04 .14 .06 .14 .84 .91 .84 1.02 .82 1.04 .80 1.04 .02 .27|-1.15 -1.125 .02 .14 .07 .14 .84 .90 .84 1.04 .79 1.04 .02 .28|-|-
sail frame brace-far L|1.13 1.15 .02 .16 .04 .14 .06 .14 .84 .91 .84 1.02 .82 1.04 .80 1.04 .02 .27|1.125 1.15 .02 .14 .07 .14 .84 .90 .84 1.04 .79 1.04 .02 .28|-|-
cross frame fence-back L|.08 .12 .78 -1.13 .86 -1.13 .86 1.13 .78 1.13|.07 .12 .775 -1.065 .865 -1.065 .865 1.065 .775 1.065|.06 .12 .77 -1.07 .87 -1.07 .87 1.07 .77 1.07|-
cross frame fence-front L|.74 .78 .78 -1.13 .86 -1.13 .86 .93 .82 .97 .83 1.03 .815 1.07 .815 1.13 .78 1.13|.74 .79 .775 -1.065 .865 -1.065 .865 .88 .82 .94 .82 1.065 .775 1.065|.74 .80 .77 -1.07 .87 -1.07 .87 1.07 .77 1.07|.74 .815 .77 -1.06 .87 -1.06 .87 1.06 .77 1.06
slab stack pack-1-case H@anodised-aluminium|-.062 -.000 0 -1.005 .02 -1.025 1.13 -1.025 1.15 -1.005 1.15 1.005 1.13 1.025 .02 1.025 0 1.005|-|-|-
slab stack pack-1-pane D@selective-absorber|-.090 -.062 .02 -.99 .035 -1.005 1.115 -1.005 1.13 -.99 1.13 .99 1.115 1.005 .035 1.005 .02 .99|-|-|-
slab stack pack-1-block H@anodised-aluminium|-|-.09 -.00 0 -.995 .03 -1.025 1.12 -1.025 1.15 -.995 1.15 .995 1.12 1.025 .03 1.025 0 .995|-|-
facet stack pack-1-pipe-low C|-1.06 1.06 .034 -.052 .034 -.038 .043 -.029 .057 -.029 .066 -.038 .066 -.052 .057 -.061 .043 -.061|-|-|-
facet stack pack-1-pipe-high C|-1.06 1.06 1.084 -.052 1.084 -.038 1.093 -.029 1.107 -.029 1.116 -.038 1.116 -.052 1.107 -.061 1.093 -.061|-|-|-
slab stack pack-2-case H@anodised-aluminium|-.152 -.090 0 -1.005 .02 -1.025 1.13 -1.025 1.15 -1.005 1.15 1.005 1.13 1.025 .02 1.025 0 1.005|-|-|-
slab stack pack-2-pane D@selective-absorber|-.180 -.152 .02 -.99 .035 -1.005 1.115 -1.005 1.13 -.99 1.13 .99 1.115 1.005 .035 1.005 .02 .99|-|-|-
slab stack pack-2-block D@anodised-aluminium|-|-.18 -.09 0 -.995 .03 -1.025 1.12 -1.025 1.15 -.995 1.15 .995 1.12 1.025 .03 1.025 0 .995|-|-
facet stack pack-2-pipe-low C|-1.06 1.06 .034 -.142 .034 -.128 .043 -.119 .057 -.119 .066 -.128 .066 -.142 .057 -.151 .043 -.151|-|-|-
facet stack pack-2-pipe-high C|-1.06 1.06 1.084 -.142 1.084 -.128 1.093 -.119 1.107 -.119 1.116 -.128 1.116 -.142 1.107 -.151 1.093 -.151|-|-|-
slab stack pack-3-case H@anodised-aluminium|-.242 -.180 0 -1.005 .02 -1.025 1.13 -1.025 1.15 -1.005 1.15 1.005 1.13 1.025 .02 1.025 0 1.005|-|-|-
slab stack pack-3-pane D@selective-absorber|-.270 -.242 .02 -.99 .035 -1.005 1.115 -1.005 1.13 -.99 1.13 .99 1.115 1.005 .035 1.005 .02 .99|-|-|-
slab stack pack-3-block H@anodised-aluminium|-|-.27 -.18 0 -.995 .03 -1.025 1.12 -1.025 1.15 -.995 1.15 .995 1.12 1.025 .03 1.025 0 .995|-|-
facet stack pack-3-pipe-low C|-1.06 1.06 .034 -.232 .034 -.218 .043 -.209 .057 -.209 .066 -.218 .066 -.232 .057 -.241 .043 -.241|-|-|-
facet stack pack-3-pipe-high C|-1.06 1.06 1.084 -.232 1.084 -.218 1.093 -.209 1.107 -.209 1.116 -.218 1.116 -.232 1.107 -.241 1.093 -.241|-|-|-
slab stack pack-4-case H@anodised-aluminium|-.332 -.270 0 -1.005 .02 -1.025 1.13 -1.025 1.15 -1.005 1.15 1.005 1.13 1.025 .02 1.025 0 1.005|-|-|-
slab stack pack-4-pane D@selective-absorber|-.360 -.332 .02 -.99 .035 -1.005 1.115 -1.005 1.13 -.99 1.13 .99 1.115 1.005 .035 1.005 .02 .99|-|-|-
slab stack pack-4-block D@selective-absorber|-|-.36 -.27 0 -.995 .03 -1.025 1.12 -1.025 1.15 -.995 1.15 .995 1.12 1.025 .03 1.025 0 .995|-|-
facet stack pack-4-pipe-low C|-1.06 1.06 .034 -.322 .034 -.308 .043 -.299 .057 -.299 .066 -.308 .066 -.322 .057 -.331 .043 -.331|-|-|-
facet stack pack-4-pipe-high C|-1.06 1.06 1.084 -.322 1.084 -.308 1.093 -.299 1.107 -.299 1.116 -.308 1.116 -.322 1.107 -.331 1.093 -.331|-|-|-
slab stack pack-rear H@anodised-aluminium|-|-|-.18 0 0 -.985 .04 -1.025 1.11 -1.025 1.15 -.985 1.15 .985 1.11 1.025 .04 1.025 0 .985|-
slab stack pack-fore D@selective-absorber|-|-|-.36 -.18 0 -.985 .04 -1.025 1.11 -1.025 1.15 -.985 1.15 .985 1.11 1.025 .04 1.025 0 .985|-
slab stack pack-whole H@anodised-aluminium|-|-|-|-.36 0 0 -1.0 .06 -1.06 1.09 -1.06 1.15 -1.0 1.15 1.0 1.09 1.06 .06 1.06 0 1.0
facet stack pack-pipes-low C|-|-1.06 1.06 .035 -.05 .05 -.03 .065 -.05 .065 -.31 .05 -.33 .035 -.31|-1.06 1.06 .03 -.06 .06 -.03 .09 -.06 .09 -.30 .06 -.33 .03 -.30|-
facet stack pack-pipes-high C|-|-1.06 1.06 1.085 -.05 1.10 -.03 1.115 -.05 1.115 -.31 1.10 -.33 1.085 -.31|-1.06 1.06 1.06 -.06 1.09 -.03 1.12 -.06 1.12 -.30 1.09 -.33 1.06 -.30|-
slab collector-b b-back O@aluminium-sheet|-.052 0 .04 -.985 1.11 -.985 1.11 .985 .04 .985|-|-|-
slab collector-b b-frame-low H@anodised-aluminium|-.09 0 0 -1.005 .02 -1.025 1.13 -1.025 1.11 -.985 .04 -.985 .04 .985 0 1.005|-|-|-
slab collector-b b-frame-high L@anodised-aluminium|-.09 0 0 1.005 .02 1.025 1.13 1.025 1.15 1.005 1.15 -1.005 1.13 -1.025 1.11 -.985 1.11 .985 .04 .985|-|-|-
slab collector-b b-case H@anodised-aluminium|-|-.07 0 0 -.995 .03 -1.025 1.12 -1.025 1.15 -.995 1.15 .995 1.12 1.025 .03 1.025 0 .995|-.06 0 0 -.985 .04 -1.025 1.11 -1.025 1.15 -.985 1.15 .985 1.11 1.025 .04 1.025 0 .985|-
slab collector-b b-pane D@selective-absorber|-.082 -.052 .04 -.985 1.11 -.985 1.11 .985 .04 .985|-.082 -.05 .05 -.975 1.10 -.975 1.10 .975 .05 .975|-.082 -.04 .06 -.965 1.09 -.965 1.09 .965 .06 .965|-
slab collector-b b-slab D@selective-absorber|-|-|-|-.085 .04 0 -1.0 .06 -1.06 1.09 -1.06 1.13 -1.02 1.13 1.02 1.09 1.06 .06 1.06 0 1.0
slab collector-b b-harp C|-.086 -.06 .155 -.94 .173 -.94 .173 -.888 1.03 -.888 1.03 -.872 .173 -.872 .173 -.668 1.03 -.668 1.03 -.652 .173 -.652 .173 -.448 1.03 -.448 1.03 -.432 .173 -.432 .173 -.228 1.03 -.228 1.03 -.212 .173 -.212 .173 -.008 1.03 -.008 1.03 .008 .173 .008 .173 .212 1.03 .212 1.03 .228 .173 .228 .173 .432 1.03 .432 1.03 .448 .173 .448 .173 .652 1.03 .652 1.03 .668 .173 .668 .173 .872 1.03 .872 1.03 .888 .173 .888 .173 .94 .155 .94|-.087 -.05 .09 -.9 .12 -.9 .12 -.765 1.05 -.765 1.05 -.735 .12 -.735 .12 -.39 1.05 -.39 1.05 -.36 .12 -.36 .12 -.015 1.05 -.015 1.05 .015 .12 .015 .12 .36 1.05 .36 1.05 .39 .12 .39 .12 .735 1.05 .735 1.05 .765 .12 .765 .12 .9 .09 .9|-.089 -.03 1.08 -.95 1.08 .95 1.02 .95 1.02 .63 .13 .63 .13 .57 1.02 .57 1.02 .03 .13 .03 .13 -.03 1.02 -.03 1.02 -.57 .13 -.57 .13 -.63 1.02 -.63 1.02 -.95|-.09 -.01 1.03 -1.06 1.09 -1.06 1.15 -1.0 1.15 1.0 1.09 1.06 1.03 1.06
slab collector-b b-harp-head C|-.086 -.06 1.03 -.94 1.048 -.94 1.048 .94 1.03 .94|-|-|-
slab collector-b b-dirt V@solar-glass|-.0895 -.06 .04 -.985 .04 .985 .105 .985 .078 .66 .118 .30 .080 -.08 .108 -.54 .082 -.78 .128 -.985|-|-|-
facet collector-b b-pipe-low C|-1.06 1.06 .034 -.052 .034 -.038 .043 -.029 .057 -.029 .066 -.038 .066 -.052 .057 -.061 .043 -.061|-1.06 1.06 .03 -.053 .03 -.037 .042 -.025 .058 -.025 .07 -.037 .07 -.053 .058 -.065 .042 -.065|-1.06 1.06 .03 -.025 .09 -.025 .09 -.055 .03 -.055|-
facet collector-b b-pipe-high C|-1.06 1.06 1.084 -.052 1.084 -.038 1.093 -.029 1.107 -.029 1.116 -.038 1.116 -.052 1.107 -.061 1.093 -.061|-1.06 1.06 1.08 -.053 1.08 -.037 1.092 -.025 1.108 -.025 1.12 -.037 1.12 -.053 1.108 -.065 1.092 -.065|-1.06 1.06 1.05 -.02 1.11 -.02 1.11 -.055 1.05 -.055|-
slab collector-b b-rail-near O@anodised-aluminium|0 .04 0 -.61 .01 -.62 1.14 -.62 1.15 -.61 1.15 -.59 1.14 -.58 .01 -.58 0 -.59|0 .04 0 -.61 .02 -.63 1.13 -.63 1.15 -.61 1.15 -.59 1.13 -.57 .02 -.57 0 -.59|0 .04 0 -.62 .04 -.66 1.11 -.66 1.15 -.62 1.15 -.58 1.11 -.54 .04 -.54 0 -.58|-
slab collector-b b-rail-far O@anodised-aluminium|0 .04 0 .59 .01 .58 1.14 .58 1.15 .59 1.15 .61 1.14 .62 .01 .62 0 .61|0 .04 0 .59 .02 .57 1.13 .57 1.15 .59 1.15 .61 1.13 .63 .02 .63 0 .61|0 .04 0 .58 .04 .54 1.11 .54 1.15 .58 1.15 .62 1.11 .66 .04 .66 0 .62|-
slab collector-a a-back O@aluminium-sheet|-.052 0 .04 -.985 1.11 -.985 1.11 .985 .04 .985|-|-|-
slab collector-a a-frame-low H@anodised-aluminium|-.09 0 0 -1.005 .02 -1.025 1.13 -1.025 1.11 -.985 .04 -.985 .04 .985 0 1.005|-|-|-
slab collector-a a-frame-high L@anodised-aluminium|-.09 0 0 1.005 .02 1.025 1.13 1.025 1.15 1.005 1.15 -1.005 1.13 -1.025 1.11 -.985 1.11 .985 .04 .985|-|-|-
slab collector-a a-case L@anodised-aluminium|-|-.07 0 0 -.995 .03 -1.025 1.12 -1.025 1.15 -.995 1.15 .995 1.12 1.025 .03 1.025 0 .995|-.06 0 0 -.985 .04 -1.025 1.11 -1.025 1.15 -.985 1.15 .985 1.11 1.025 .04 1.025 0 .985|-
slab collector-a a-pane D@selective-absorber|-.082 -.052 .04 -.985 1.11 -.985 1.11 .985 .04 .985|-.082 -.05 .05 -.975 1.10 -.975 1.10 .975 .05 .975|-.082 -.04 .06 -.965 1.09 -.965 1.09 .965 .06 .965|-
slab collector-a a-slab D@selective-absorber|-|-|-|-.085 .04 0 -1.0 .06 -1.06 1.09 -1.06 1.13 -1.02 1.13 1.02 1.09 1.06 .06 1.06 0 1.0
slab collector-a a-harp C|-.086 -.06 .155 -.94 .173 -.94 .173 -.888 1.03 -.888 1.03 -.872 .173 -.872 .173 -.668 1.03 -.668 1.03 -.652 .173 -.652 .173 -.448 1.03 -.448 1.03 -.432 .173 -.432 .173 -.228 1.03 -.228 1.03 -.212 .173 -.212 .173 -.008 1.03 -.008 1.03 .008 .173 .008 .173 .212 1.03 .212 1.03 .228 .173 .228 .173 .432 1.03 .432 1.03 .448 .173 .448 .173 .652 1.03 .652 1.03 .668 .173 .668 .173 .872 1.03 .872 1.03 .888 .173 .888 .173 .94 .155 .94|-.087 -.05 .09 -.9 .12 -.9 .12 -.765 1.05 -.765 1.05 -.735 .12 -.735 .12 -.39 1.05 -.39 1.05 -.36 .12 -.36 .12 -.015 1.05 -.015 1.05 .015 .12 .015 .12 .36 1.05 .36 1.05 .39 .12 .39 .12 .735 1.05 .735 1.05 .765 .12 .765 .12 .9 .09 .9|-.089 -.03 1.08 -.95 1.08 .95 1.02 .95 1.02 .63 .13 .63 .13 .57 1.02 .57 1.02 .03 .13 .03 .13 -.03 1.02 -.03 1.02 -.57 .13 -.57 .13 -.63 1.02 -.63 1.02 -.95|-.09 -.01 1.03 -1.06 1.09 -1.06 1.15 -1.0 1.15 1.0 1.09 1.06 1.03 1.06
slab collector-a a-harp-head C|-.086 -.06 1.03 -.94 1.048 -.94 1.048 .94 1.03 .94|-|-|-
facet collector-a a-pipe-low C|-1.06 1.06 .034 -.052 .034 -.038 .043 -.029 .057 -.029 .066 -.038 .066 -.052 .057 -.061 .043 -.061|-1.06 1.06 .03 -.053 .03 -.037 .042 -.025 .058 -.025 .07 -.037 .07 -.053 .058 -.065 .042 -.065|-1.06 1.06 .03 -.025 .09 -.025 .09 -.055 .03 -.055|-
facet collector-a a-pipe-high C|-1.06 1.06 1.084 -.052 1.084 -.038 1.093 -.029 1.107 -.029 1.116 -.038 1.116 -.052 1.107 -.061 1.093 -.061|-1.06 1.06 1.08 -.053 1.08 -.037 1.092 -.025 1.108 -.025 1.12 -.037 1.12 -.053 1.108 -.065 1.092 -.065|-1.06 1.06 1.05 -.02 1.11 -.02 1.11 -.055 1.05 -.055|-
slab collector-a a-rail-near O@anodised-aluminium|0 .04 0 -.61 .01 -.62 1.14 -.62 1.15 -.61 1.15 -.59 1.14 -.58 .01 -.58 0 -.59|0 .04 0 -.61 .02 -.63 1.13 -.63 1.15 -.61 1.15 -.59 1.13 -.57 .02 -.57 0 -.59|0 .04 0 -.62 .04 -.66 1.11 -.66 1.15 -.62 1.15 -.58 1.11 -.54 .04 -.54 0 -.58|-
slab collector-a a-rail-far O@anodised-aluminium|0 .04 0 .59 .01 .58 1.14 .58 1.15 .59 1.15 .61 1.14 .62 .01 .62 0 .61|0 .04 0 .59 .02 .57 1.13 .57 1.15 .59 1.15 .61 1.13 .63 .02 .63 0 .61|0 .04 0 .58 .04 .54 1.11 .54 1.15 .58 1.15 .62 1.11 .66 .04 .66 0 .62|-
slab collector-a fog O@solar-glass|-.0875 -.06 .045 -.98 .045 .20 .13 .32 .26 .20 .33 -.10 .43 -.40 .41 -.78 .30 -.98|-.092 -.05 .055 -.97 .055 .20 .14 .33 .28 .18 .43 -.42 .40 -.80 .30 -.97|-.094 -.04 .07 -.96 .07 .22 .18 .36 .46 -.44 .32 -.96|-.097 -.04 .08 -1.02 .08 .28 .24 .42 .52 -.46 .36 -1.02
slab collector-a a-dirt V@solar-glass|-.0895 -.06 .04 -.985 .04 .985 .132 .985 .112 .76 .080 .50 .108 .08 .078 -.36 .102 -.74 .090 -.985|-|-|-
facet collector-a type-plate M@anodised-aluminium|-1.029 -1.0 .50 -.018 .60 -.018 .60 -.072 .50 -.072|-1.031 -1.0 .49 -.015 .61 -.015 .61 -.065 .49 -.065|-|-
""")
s.finish(["Precise dark slabs in a rough cage: casing and pane alternate along the pack, the loose collectors show their harp as cyan light behind a near-black pane, and the fogged field on the foremost one, where the harp goes dark, tells that it is used.",
          "Präzise dunkle Platten in einem groben Käfig: Gehäuse und Scheibe wechseln sich im Paket ab, die losen Kollektoren zeigen ihre Harfe als Zyanlicht hinter fast schwarzer Scheibe, und das beschlagene Feld auf dem vordersten, in dem die Harfe erlischt, erzählt vom Gebrauch.",
          "Collector 2050 by 1150 by 90 mm, frame 860 by 2300 mm, 1250 mm high; the collectors stand 150 mm above the top rails. Frame lips, risers and header pipes are wider than the true ones.",
          "Kollektor 2050 mal 1150 mal 90 mm, Gestell 860 mal 2300 mm, 1250 mm hoch; die Kollektoren stehen 150 mm über die oberen Riegel vor. Rahmenlippen, Steigrohre und Sammelrohre sind breiter als die echten."],
    [["Each end frame one portal with gusseted corners; frame lip 40 mm as a mitred pair of a darker and a lighter angle; nine risers of 16 mm instead of nineteen; header pipes run through as octagonal rods of 32 mm; the fog as one faceted field, the dirt as a faceted band of 40 to 90 mm in a paler blue along the lower glass edge of A and B, the lower header raised by 65 mm to clear it; a split end on the front fence rail; the type plate as the only magenta.",
      "Jeder Endrahmen ein Portal mit verstärkten Ecken; Rahmenlippe 40 mm als Gehrungspaar aus dunklerem und hellerem Winkel; neun Steigrohre von 16 mm statt neunzehn; Sammelrohre laufen als achteckige Stäbe von 32 mm durch; der Beschlag als ein facettiertes Feld, der Schmutz als facettiertes Band von 40 bis 90 mm in hellerem Blau entlang der unteren Glaskante von A und B, der untere Sammler dafür 65 mm höher; ein abgesplittertes Ende am vorderen Zaunriegel; das Typenschild als einziges Magenta.",
      "Rail end caps, nails, timber grain, the step between stub and cap.",
      "Endkappen der Schienen, Nägel, Holzmaserung, der Absatz zwischen Stutzen und Kappe."],
     ["Pack as four slabs in alternating navy, their pipe ends joined to one bar per height; loose collector as casing and raised pane, five risers of 30 mm; rails 60 mm, sole plates 60 mm high, brace boards 25 mm thick.",
      "Paket als vier Platten in wechselndem Marineblau, ihre Rohrenden zu einem Stab je Höhe verbunden; loser Kollektor als Gehäuse und erhabene Scheibe, fünf Steigrohre von 30 mm; Schienen 60 mm, Schwellen 60 mm hoch, Strebenbretter 25 mm dick.",
      "Mitred frame lips, the dirt band, the upper header behind the glass, separate caps of the pack.",
      "Gehrungen der Rahmenlippen, das Schmutzband, der obere Sammler hinter dem Glas, einzelne Kappen des Pakets."],
     ["Pack as two slabs of 180 mm; each loose collector one casing with two rails of 120 mm on its back; upper header and three risers of 60 mm are one cyan comb, the header pipes flat bars of 60 mm; posts and top rails 80 mm, fence rails 100 mm high.",
      "Paket als zwei Platten von 180 mm; jeder lose Kollektor ein Gehäuse mit zwei Schienen von 120 mm auf der Rückseite; oberer Sammler und drei Steigrohre von 60 mm sind ein Zyankamm, die Sammelrohre flache Stäbe von 60 mm; Pfosten und obere Riegel 80 mm, Zaunriegel 100 mm hoch.",
      "Brace boards, type plate, split rail end.",
      "Strebenbretter, Typenschild, abgesplittertes Riegelende."],
     ["Bearers and sole plates as one plinth; end frames as portals of 90 mm; pack one block; each loose collector one dark slab of 125 mm with a cyan header band of 120 mm along its upper edge; the fog as one pale field of 1.4 m.",
      "Lagerhölzer und Schwellen als ein Sockel; Endrahmen als Portale von 90 mm; Paket ein Block; jeder lose Kollektor eine dunkle Platte von 125 mm mit einem Zyanband von 120 mm entlang der Oberkante; der Beschlag als ein helles Feld von 1.4 m.",
      "Risers, casing lips, mounting rails, pipe caps, rear fence rail, braces.",
      "Steigrohre, Gehäuselippen, Montageschienen, Rohrkappen, hinterer Zaunriegel, Streben."]])
fine_lines(s, {50: 0.14, 100: 0.11, 200: 0.08, 500: 0.04}, {50: 0.11, 100: 0.09, 200: 0.06, 500: 0.03})
paint_order(s)
