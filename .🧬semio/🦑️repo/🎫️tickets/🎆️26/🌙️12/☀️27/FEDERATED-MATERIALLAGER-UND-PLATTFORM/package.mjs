import assert from 'node:assert/strict'
import {demo,serve} from './🗑️generated/final/server.mjs'
const servers=[]
try{
 for(const c of demo(16270))servers.push(await serve(c))
 for(const port of [16270,16271]){
 const url='http://127.0.0.1:'+port
 const css=await (await fetch(url+'/theme.css')).text()
 assert(css.includes('Anta')&&css.includes('.h-full {'))
 assert((await (await fetch(url+'/app.js')).text()).includes('component'))
 const assets=[...css.matchAll(/url\("(\/🖼️assets\/[^"]+)"/gu)]
 assert(assets.length>0)
 for(const [,asset] of assets)assert.equal((await fetch(url+asset)).status,200)
 console.log(port,assets.length,'OK')
 }
}finally{servers.forEach(s=>s.close())}
