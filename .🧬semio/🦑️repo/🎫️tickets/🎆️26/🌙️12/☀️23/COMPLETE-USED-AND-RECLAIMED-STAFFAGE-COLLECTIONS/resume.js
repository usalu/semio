export const meta = {
  name: 'staffage-resume',
  description: 'Handcrafts staffage assets end to end: realistic author, review, five styles, review, fixes',
  phases: [{ title: 'Realistic' }, { title: 'Review' }, { title: 'Styles' }, { title: 'Style review' }, { title: 'Fixes' }],
}
const STYLES = ['goofy', 'aquarell', 'manga', 'futuristic', 'retro']
const K = '/private/tmp/K'
const DONE = { type: 'object', properties: { published: { type: 'boolean' }, open: { type: 'string', description: 'what is open, at most 60 words' } }, required: ['published', 'open'] }
const FINDINGS = { type: 'object', properties: { defects: { type: 'array', items: { type: 'object', properties: { style: { type: 'string', enum: ['realistic', ...STYLES] }, text: { type: 'string' } }, required: ['style', 'text'] } }, looked: { type: 'string' } }, required: ['defects', 'looked'] }
async function model(prompt, label, phase) {
  let last = null
  for (let attempt = 0; attempt < 4; attempt++) {
    const opts = { label: attempt ? `${label} #${attempt + 1}` : label, phase, schema: DONE, agentType: 'general-purpose', ...(attempt < 2 ? { model: 'fable', effort: 'medium' } : { model: 'opus', effort: 'high' }) }
    const again = attempt ? `\nAn earlier agent stopped before it was published (${last ? last.open : 'cut off'}). Its files are saved: continue them, do not start over.` : ''
    const result = await agent(prompt + again, opts).catch(() => null)
    if (result) last = result
    if (result && result.published) return result
  }
  log(`${label}: NOT published after four attempts: ${last ? last.open : 'no answer'}`)
  return last ?? { published: false, open: 'no answer' }
}
const review = (prompt, label, phase) => agent(prompt, { label, phase, schema: FINDINGS, agentType: 'general-purpose', model: 'sonnet', effort: 'medium' }).catch(() => null)
const BAR = 'Report only defects that a viewer of the site would notice or that make the object wrong: floating or detached parts, parts missing in a pose or at a scale, hollow things closed by a lid, unrecognisable object, drawings drowned in black contour, wrong paint order, empty views, broken proportions, a trace of use named in the texts but not drawn at 1:50. No taste, no wishes. Name scale, view, pose and part. You change no file of any asset. Tool calls may wait for a memory slot: timeout 600000 ms, repeat on exit 241, 137 or 143, no background jobs.'

const repair = (slug, style, texts) => style === 'realistic'
  ? model(`Asset \`${slug}\` (realistic) is published; a reviewer found defects. K = ${K}. Rules: ${K}/brief.md sections "Tools" and "Done means", ${K}/lean-realistic.md. An earlier agent may have fixed part of them already: look first. Check each finding by looking; fix the true ones in the author script, prove, publish again, note it in the report; keep bone ids. Findings:\n${texts.map(text => '- ' + text).join('\n')}`, `fix ${slug}`, 'Fixes')
  : model(`Asset \`${slug}\`, style \`${style}\` is published; a reviewer found defects. K = ${K}. Rules: ${K}/lean-style.md. An earlier agent may have fixed part of them already: look first. Check each finding by looking; fix the true ones in K/🧰️${style}/${slug}.py, run the tools, look again, publish again, replace the kept contact sheets, correct the report section. Findings:\n${texts.map(text => '- ' + text).join('\n')}`, `fix ${style} ${slug}`, 'Fixes')

const realistic = async item => {
  if (item.published) return { published: true, open: '' }
  return model(`Your asset: \`${item.slug}\`. Follow completely ${K}/lean-realistic.md (K = ${K}, a link to the ticket folder). ${item.note ?? 'Look first whether files are saved in K/assets/<slug>/.'}`, `author ${item.slug}`, 'Realistic')
}
const checked = async (state, item) => {
  if (!state || !state.published) return null
  if (item.fixes && item.fixes.realistic) await repair(item.slug, 'realistic', item.fixes.realistic)
  if (item.reviewed) return state
  const seen = await review(`Review the published realistic staffage asset \`${item.slug}\`. Its row: grep '| ${item.slug} |' ${K}/assign.md (gives collection; the catalogue folder of the row stands in ${K}/assign.json, key "folder"); its report ${K}/reports/${item.slug}.md. Render its board from the real ticket folder (cd "$(readlink ${K})" && bash review.sh <folder> ${item.slug}) and look at the board and, where something is unclear, at the single sheets beside it with the Read tool. ${BAR} Use style "realistic".${item.known ? ` The author itself names these gaps; judge each and report the ones that breach ${K}/brief.md: ${item.known}` : ''}`, `review ${item.slug}`, 'Review')
  if (seen && seen.defects.length) await model(`Asset \`${item.slug}\` (realistic) is published; a reviewer found defects. K = ${K}. Rules: ${K}/brief.md sections "Tools" and "Done means", ${K}/lean-realistic.md. Check each finding by looking; fix the true ones in the author script, prove, publish again, note it in the report; keep bone ids. Findings:\n${seen.defects.map(d => '- ' + d.text).join('\n')}`, `fix ${item.slug}`, 'Fixes')
  return state
}
const styled = async (state, item) => {
  if (!state) return null
  const wanted = item.styles ?? (item.published ? [] : STYLES)
  const results = await parallel(wanted.map(style => () => model(`Your asset: \`${item.slug}\`, style \`${style}\`. Follow completely ${K}/lean-style.md (K = ${K}, a link to the ticket folder).`, `${style} ${item.slug}`, 'Styles')))
  return Object.fromEntries(wanted.map((style, index) => [style, results[index]]))
}
const judged = async (state, item) => {
  if (!state) return { slug: item.slug, styles: null }
  if (item.judged) {
    await parallel(STYLES.filter(style => item.fixes && item.fixes[style]).map(style => () => repair(item.slug, style, item.fixes[style])))
    return { slug: item.slug, styles: state, reviewed: true }
  }
  const seen = await review(`Review the five style renditions (${STYLES.join(', ')}) of the staffage asset \`${item.slug}\`. The final contact sheets are ${K}/🗑️generated/accept/<style>/${item.slug}.<scale>.png (render a missing one with the preview command in ${K}/styles-brief.md). Look at all of them with the Read tool; also render for each style the pose of the asset that moves its parts farthest at scale 200. Run both checks of ${K}/styles-brief.md per style. ${BAR} A style must also be unmistakably that style (${K}/style-notes-<style>.md, first page) and drawn for itself, not the realistic model recoloured.`, `style review ${item.slug}`, 'Style review')
  if (seen) {
    const wrong = STYLES.filter(style => seen.defects.some(d => d.style === style))
    await parallel(wrong.map(style => () => model(`Asset \`${item.slug}\`, style \`${style}\` is published; a reviewer found defects. K = ${K}. Rules: ${K}/lean-style.md. Check each finding by looking; fix the true ones in K/🧰️${style}/${item.slug}.py, run the tools, look again, publish again, replace the kept contact sheets, correct the report section. Findings:\n${seen.defects.filter(d => d.style === style).map(d => '- ' + d.text).join('\n')}`, `fix ${style} ${item.slug}`, 'Fixes')))
  }
  log(`${item.slug}: finished, ${seen ? seen.defects.length : 'no'} findings handled`)
  return { slug: item.slug, styles: state, reviewed: !!seen }
}
return pipeline(args, realistic, checked, styled, judged)
