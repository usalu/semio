export const meta = {
  name: 'staffage-polish',
  description: 'Corrects the documented polish list of published style renditions',
  phases: [{ title: 'Polish' }],
}
const K = '/private/tmp/K'
const DONE = { type: 'object', properties: { published: { type: 'boolean' }, open: { type: 'string' } }, required: ['published', 'open'] }
return parallel(args.map(job => async () => {
  for (let attempt = 0; attempt < 4; attempt++) {
    const result = await agent(`Correct the published staffage rendition(s) of style \`${job.style}\`: ${job.assets.map(a => '`' + a + '`').join(', ')}. K = ${K} (a link to the ticket folder). Rules and tools: ${K}/lean-style.md; the scripts are ${K}/🧰️${job.style}/<slug>.py. Job: ${job.job}\nChange only what the job needs, by hand in the scripts, scale by scale; run the tools, look at every changed sheet before and after, publish again, correct the report section.${attempt ? ' An earlier agent was cut off: look at what is already done and continue.' : ''}`, { label: `${job.style} ${job.assets.length > 1 ? job.assets.length + ' assets' : job.assets[0]}`, phase: 'Polish', schema: DONE, agentType: 'general-purpose', ...(attempt < 2 ? { model: 'fable', effort: 'medium' } : { model: 'opus', effort: 'high' }) }).catch(() => null)
    if (result && result.published) return { ...job, ...result }
  }
  return { ...job, published: false }
}))
