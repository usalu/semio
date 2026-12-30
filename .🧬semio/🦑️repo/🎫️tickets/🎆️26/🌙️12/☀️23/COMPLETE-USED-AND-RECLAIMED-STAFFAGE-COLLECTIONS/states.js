export const meta = { name: 'staffage-state-fixes', description: 'Corrects parts that pass the ground in a pose or clip and drawings that disagree with their body in a pose', phases: [{ title: 'Fixes' }] }
const K = '/private/tmp/K'
const DONE = { type: 'object', properties: { published: { type: 'boolean' }, open: { type: 'string', description: 'last measured lines and what is open, at most 80 words' } }, required: ['published', 'open'] }
return parallel(args.map(slug => async () => {
  let last = null
  for (let attempt = 0; attempt < 4; attempt++) {
    const r = await agent(`Asset \`${slug}\` is complete and published in all six styles, but a sweep over every pose and clip found defects that no validator covers. K = ${K} (link to the ticket folder; work from the real path: cd "$(readlink ${K})"). Rules: K/brief.md sections "Tools" and "Done means", K/lean-realistic.md, K/lean-style.md.
Measure (BUN as in the brief, both through python3 slot.py):
(a) \`$BUN prove-every-pose.ts ${slug}\`: 2D drawing against 3D body in every pose. Goal: 0 misses. Usual causes: a part that exists only in 2D or only in 3D, a part on another bone than its solid, a missing solid hint or placement of a turned part, ends that differ when turned, a wall or frame drawn in one view only.
(b) \`$BUN ground.ts ${slug}\` and the same with \`--style goofy|aquarell|manga|futuristic|retro\`: parts that pass the ground in a pose or inside a clip. Goal: nothing deeper than 5 mm except foundations, footings and posts that belong in the ground (state them). Usual causes: a clip that tilts or swings an object before it is lifted (lift first, add a key), a turned part that is not raised.
Correct the causes by hand in the author script K/assets/${slug}/ at every scale concerned and, where a rendition has its own fault, in K/🧰️<style>/${slug}.py. Keep bone ids and the default pose. Never weaken a limit. Read K/reports/used-tuba.md, last section, for how such a correction was done. Then prove, look at the corrected poses in 2D and 3D and at one instant of every changed clip, publish, run both style checks for all five styles (a changed rig needs the renditions checked), publish again if a rendition changed, note it in K/reports/${slug}.md.${attempt ? `\nAn earlier agent stopped before it was done (${last ? last.open : 'cut off'}); its files are saved: continue.` : ''}`, { label: `${slug}${attempt ? ' #' + (attempt + 1) : ''}`, phase: 'Fixes', schema: DONE, agentType: 'general-purpose', ...(attempt < 2 ? { model: 'fable', effort: 'medium' } : { model: 'opus', effort: 'high' }) }).catch(() => null)
    if (r) last = r
    if (r && r.published) return { slug, ...r }
  }
  return { slug, published: false, open: last ? last.open : 'no answer' }
}))
