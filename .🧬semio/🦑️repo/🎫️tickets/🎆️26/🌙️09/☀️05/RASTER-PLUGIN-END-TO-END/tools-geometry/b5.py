import sys; sys.path.insert(0,'.'); from edit import edit
X="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any"
p=X+"/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio"
s=open(p).read()
assert "tag=26" not in s
s=s.rstrip("\n")+"\n# The rectangle export and composite cover.\nrecord change-canvas tag=26\nfield payload bytes\n# The persisted guide lines.\nrecord change-guides tag=27\nfield payload bytes\n# Whether a layer is clipped to the one below it.\nrecord change-layer-clipping tag=28\nfield payload bytes\n"
open(p,"w").write(s)
g=X+"/🚪️io/📝️text/🧬️mutations/📖️.grammar.semio"
edit(g,("     / retouch-stroke\n","     / retouch-stroke / change-canvas / change-guides / change-layer-clipping\n"),
 ('change-layer-locked = "change-layer-locked" "id" "=" value "expected" "=" BOOL "locked" "=" BOOL\n','''change-layer-locked = "change-layer-locked" "id" "=" value "expected" "=" BOOL "locked" "=" BOOL
change-layer-clipping = "change-layer-clipping" "id" "=" value "clipping" "=" BOOL
change-canvas = "change-canvas" SP "expected" "{" (SP literal)* SP "}" SP "canvas" "{" (SP literal)* SP "}"
change-guides = "change-guides" SP "expected" "=" "[" (literal)* "]" SP "guides" "=" "[" (literal)* "]"
'''))
g=X+"/🚪️io/📝️text/🧬️mutations/📖️mutations.grammar.semio"
s=open(g).read(); i=s.index("op-stmt ="); j=s.index("\n\n",i) if "\n\n" in s[i:] else len(s)
print(s[i:i+900])
