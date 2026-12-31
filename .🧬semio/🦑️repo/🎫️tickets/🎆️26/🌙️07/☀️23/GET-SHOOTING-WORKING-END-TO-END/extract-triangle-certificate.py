from pathlib import Path
import textwrap

base = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🌐️sphere-cut')
interacting = base / 'interacting-cut.ts'
transverse = base / 'transverse-overlap.ts'
hull = base / 'float32-hull.ts'
source = interacting.read_text()
start = source.index('    const sub = (a: ExactPoint', source.index('Oblique overlap pair budget exceeded'))
loops = source.index('    for (let i = 0; i < beltIndices.length; i += 3)', start)
sat = textwrap.dedent(source[start:loops])
body_start = source.index('        charge();\n        const left = beltIndices', loops)
body_end = source.index('        if (checks - lastYield >= 256)', body_start)
body = textwrap.dedent(source[body_start:body_end])
body = body.replace('const left = beltIndices.slice(i, i + 3);\nconst right = enclosedIndices.slice(j, j + 3);\n', '')
body = body.replace('throw new RangeError("Float32 oblique cutter patches intersect beyond the shared rim");', 'return false;')
helper = '/** 🔺 Proves two Float32 triangles meet only at their shared indexed vertices or edge. */\nexport function certifyFloat32TriangleSeparation(points: readonly ExactPoint[], positions: readonly number[], left: number[], right: number[], charge: () => void): boolean {\n' + textwrap.indent(sat + body + 'return true;\n', '  ') + '}\n\n'
new_hull = hull.read_text().replace('/** 🧊 Builds', helper + '/** 🧊 Builds', 1)

def rewrite(path, first, second, progress):
    text = path.read_text().replace('import { generateFloat32Hull,', 'import { certifyFloat32TriangleSeparation, generateFloat32Hull,', 1)
    start = text.index('    const sub = (a: ExactPoint', text.index('Oblique overlap pair budget exceeded'))
    loops = text.index('    for (let i = 0; i < ' + first + '.length; i += 3)', start)
    begin = text.index('        charge();\n        const left = ' + first, loops)
    end = text.index('        if (' + progress + ' - lastYield >= 256)', begin)
    call = '        if (!certifyFloat32TriangleSeparation(points, positions, ' + first + '.slice(i, i + 3), ' + second + '.slice(j, j + 3), charge)) {\n          throw new RangeError("Float32 oblique cutter patches intersect beyond the shared rim");\n        }\n'
    return text[:start] + text[loops:begin] + call + text[end:]

new_interacting = rewrite(interacting, 'beltIndices', 'enclosedIndices', 'checks')
new_transverse = rewrite(transverse, 'cutterIndices[0]', 'cutterIndices[1]', 'work.used')
hull.write_text(new_hull)
interacting.write_text(new_interacting)
transverse.write_text(new_transverse)
