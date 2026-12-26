import sys; sys.path.insert(0,'.'); from edit import edit
X="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any"
g=X+"/🚪️io/📝️text/🧬️mutations/📖️mutations.grammar.semio"
edit(g,("        | change-layer-adjustment-kind | add-layer-asset | remove-layer-asset\n","        | change-layer-adjustment-kind | add-layer-asset | remove-layer-asset\n        | change-canvas | change-guides | change-layer-clipping\n"),
 ('change-layer-visible = "change-layer-visible" "id" "=" value "new-visible" "=" BOOL\n','''change-layer-visible = "change-layer-visible" "id" "=" value "new-visible" "=" BOOL
change-layer-clipping = "change-layer-clipping" "id" "=" value "clipping" "=" BOOL
change-canvas = "change-canvas" "expected" block "canvas" block
change-guides = "change-guides" "expected" "=" "[" value* "]" "guides" "=" "[" value* "]"
'''))
