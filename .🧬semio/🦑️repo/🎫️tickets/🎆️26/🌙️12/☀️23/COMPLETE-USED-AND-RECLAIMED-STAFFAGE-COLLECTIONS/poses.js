export const meta = { name: 'staffage-pose-fixes', description: 'Corrects realistic assets whose 2D and 3D disagree in secondary poses', phases: [{ title: 'Fixes' }] }
const K = '/private/tmp/K'
const DONE = { type: 'object', properties: { published: { type: 'boolean' }, open: { type: 'string' } }, required: ['published', 'open'] }
return parallel(args.map(slug => async () => {
  for (let attempt = 0; attempt < 4; attempt++) {
    const r = await agent(`Asset \`${slug}\` (realistic) is published, but its 2D drawing and its 3D body disagree in poses other than the default one. K = ${K}. Rules: ${K}/brief.md sections "Tools" and "Done means" and ${K}/lean-realistic.md. Measure from the real ticket folder: cd "$(readlink ${K})" && python3 slot.py $BUN prove-every-pose.ts ${slug} (BUN as in the brief): it lists every pose, scale and view with its miss. Find the causes (a part drawn on another bone than its solid, a solid hint or placement missing for a turned part, a part that exists only in 2D or 3D, ends that differ when turned), correct them in the author script K/assets/${slug}/ at every scale concerned until it reports 0 misses, prove, look at the poses in 2D and 3D, publish again, note it in the report. Keep bone ids and the default pose unchanged: style modellers work on this asset at the same time. Never weaken a limit.`, { label: `poses ${slug}`, phase: 'Fixes', schema: DONE, agentType: 'general-purpose', ...(attempt < 2 ? { model: 'fable', effort: 'medium' } : { model: 'opus', effort: 'high' }) }).catch(() => null)
    if (r && r.published) return { slug, ...r }
  }
  return { slug, published: false }
}))
