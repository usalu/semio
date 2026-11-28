import sys,os
sys.argv=['x']
__file__="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/norm-plumb.py";exec(open(__file__,encoding='utf8').read())
V='️'
fam='🫨️en1998'
diffroot=f'{NORM}/🗿️artifacts/{fam}/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff'
new=[('semio-s-artifact-norm-en1998-diff-rows-'+s,e+V+s) for e,s in [('🏢','buildings'),('🌉','bridges'),('⛰','geotechnical'),('🏭','assets')]]
plumb_rows(fam,'en1998','semio-s-artifact-norm-en1998-diff',new,diffroot)
print('ok')
