import { createHash } from 'node:crypto';
import { lstat, readFile, readdir, realpath } from 'node:fs/promises';
import { isAbsolute, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gunzipSync } from 'node:zlib';
import { readSitePromotionCandidateV1 } from '../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts';

const unused = ['🖼️assets/🖼️images', '🖼️assets/🌱️metabolism', '🖼️assets/🗺️tile-proxy', '🖼️assets/🏚️abbau-aufbau', '🖼️assets/🏗️builder', '🖼️assets/📦️packages', '🖼️assets/🔍️resolver', '🖼️assets/🌐️published-page', '🔌️plugin-modules/🪺️nest/🧾️sources.json', '🔌️plugin-modules/🪺️nest/interfaces'];
const omitted = new Set(['index.html', '404.html', '🌐️.html', '.semio-artifact.json', '🧾️packed.json']);
const included = p => !omitted.has(p) && !p.endsWith('.d.ts') && !unused.some(x => p === x || p.startsWith(x + '/'));
const hash = data => createHash('sha256').update(data).digest('hex');
const fail = message => { throw Error(message); };
async function files(root, parent = '') {
  const result = [];
  for (const entry of await readdir(join(root,parent), {withFileTypes:true})) {
    const path = parent ? parent + '/' + entry.name : entry.name;
    if (entry.isDirectory()) result.push(...await files(root,path));
    else if (entry.isFile()) result.push(path);
    else fail('Unowned raw Vite entry: '+path);
  }
  return result.sort();
}
async function owned(root, path) {
  if (!path || isAbsolute(path) || path.split('/').some(x=>!x || x === '.' || x === '..') || path.includes('\\')) fail('Unsafe asset path');
  const file=join(root,...path.split('/')), stat=await lstat(file), real=await realpath(file), dist=relative(root,real);
  if (!stat.isFile() || stat.isSymbolicLink() || !dist || dist==='..' || dist.startsWith('..'+sep) || isAbsolute(dist)) fail('Unowned file: '+path);
  return readFile(file);
}

/** Checks the exact raw inputs represented by a fully authenticated local-site candidate. */
export async function verifyCandidateBinding(rawPath, result, variant) {
  if (result.version !== 1 || result.variant !== variant || result.owner !== 'os-dev:local-site-candidate:'+variant+':react' || typeof result.path !== 'string' || typeof result.receiptSha256 !== 'string') fail('Native candidate identity differs');
  const raw=await realpath(rawPath), candidate=await realpath(result.path);
  if (raw===candidate || raw.startsWith(candidate+sep) || candidate.startsWith(raw+sep)) fail('Independent raw and candidate roots required');
  const view=await readSitePromotionCandidateV1(candidate,result.receiptSha256);
  if (view.release) fail('Versioned candidate requires a distinct binding policy');
  const witnessed=new Set(view.files.map(row=>row.path));
  if (!witnessed.has('semio-site.json')) fail('Candidate lacks an authenticated static-site manifest');
  const manifest=JSON.parse((await owned(candidate,'semio-site.json')).toString('utf8'));
  if (manifest.version!==1 || !Array.isArray(manifest.files) || !Array.isArray(manifest.entries)) fail('Invalid packed manifest');
  const split=new Map();
  for (const item of manifest.files) {
    if (typeof item.path!=='string' || !item.path.startsWith('/') || !Array.isArray(item.parts)) fail('Invalid split entry');
    const name=decodeURIComponent(item.path.slice(1));
    if (split.has(name)) fail('Duplicate split entry');
    for (const part of item.parts) if (typeof part.path!=='string' || !part.path.startsWith('/') || !witnessed.has(decodeURIComponent(part.path.slice(1)))) fail('Unwitnessed split part');
    split.set(name,item);
  }
  const html=(await owned(raw,'index.html')).toString('utf8');
  const entries=[];
  for (const match of html.matchAll(/<script\b([^>]*)\ssrc="([^"]*)"([^>]*)><\/script>/gu)) {
    if (!/(?:^|\s)type="module"(?:\s|$)/u.test(match[1]+' '+match[3])) continue;
    const url=new URL(match[2], 'https://static-site.invalid/index.html');
    if (url.origin!=='https://static-site.invalid') fail('External module entry');
    entries.push(url.pathname+url.search+url.hash);
  }
  if (!entries.length || entries.some(entry=>!manifest.entries.includes(entry))) fail('Candidate entry differs from raw Vite entry');
  const rawNames=await files(raw), rawSet=new Set(rawNames);
  for (const name of split.keys()) if (!rawSet.has(name)) fail('Split source is absent from raw Vite output: '+name);
  let prefix, checked=0;
  for (const name of rawNames.filter(included)) {
    const input=await owned(raw,name), item=split.get(name);
    if (item) {
      if (item.bytes!==input.length || item.sha256!==hash(input)) fail('Split raw source differs: '+name);
      const chunks=[];
      for (const part of item.parts) {
        const path=decodeURIComponent(part.path.slice(1)), bytes=await owned(candidate,path);
        if (part.bytes!==bytes.length || !path.endsWith('/'+hash(bytes)+'.gzpart')) fail('Split part differs: '+path);
        chunks.push(bytes);
      }
      const encoded=Buffer.concat(chunks);
      if (item.encoding!==undefined && item.encoding!=='identity') fail('Unknown split encoding');
      const recovered=item.encoding==='identity' ? encoded : gunzipSync(encoded,{maxOutputLength:input.length+1});
      if (!recovered.equals(input)) fail('Split parts do not recover raw source: '+name);
      split.delete(name);
    } else {
      if (!witnessed.has(name)) fail('Candidate lacks raw file: '+name);
      const output=await owned(candidate,name);
      if (/\.m?js$/u.test(name)) {
        if (output.length<=input.length || !output.subarray(output.length-input.length).equals(input)) fail('Candidate script differs: '+name);
        const lead=output.subarray(0,output.length-input.length);
        if (lead.at(-1)!==10 || (prefix && !lead.equals(prefix))) fail('Unknown candidate script prefix');
        prefix ??= lead;
      } else if (!output.equals(input)) fail('Candidate asset differs: '+name);
    }
    checked++;
  }
  if (!checked || !prefix) fail('Missing candidate browser inputs');
  return {variant,checked,receiptSha256:result.receiptSha256};
}

if (process.argv[1] && resolve(process.argv[1])===fileURLToPath(import.meta.url)) {
  const [two,three,first,second,...extra]=process.argv.slice(2);
  if (!two || !three || !first || !second || extra.length) fail('Usage: candidate-binding.mjs RAW_2D RAW_3D RESULT_2D RESULT_3D');
  const results=await Promise.all([readFile(first,'utf8').then(JSON.parse),readFile(second,'utf8').then(JSON.parse)]);
  for (const row of await Promise.all([verifyCandidateBinding(two,results[0],'nest2d'),verifyCandidateBinding(three,results[1],'nest3d')])) console.log('Bound candidate:',row.variant,row.checked,'raw files');
}
