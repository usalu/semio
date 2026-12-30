from pathlib import Path
source = (Path.cwd() / '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs').read_text()
row = source.split('fn rule_row(', 1)[1].split('fn tile_sections(', 1)[0]
assert '"swap"' in row and '"tileAId"' in row and '"tileBId"' in row, 'selected rule has no endpoint swap action'
print('Selected rule exposes an endpoint swap')
