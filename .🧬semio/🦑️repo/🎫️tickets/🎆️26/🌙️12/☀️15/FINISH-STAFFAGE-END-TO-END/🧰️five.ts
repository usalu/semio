import {readFileSync,existsSync} from "node:fs";
import {measureAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import {DEFAULT_PRINT_PROFILE,measureSuitability} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
import {findingsOfText} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🩺️findings/🧵️worker/🟦️.ts"
const paths=process.argv.slice(2)
for(const path of paths){
const text=readFileSync(path,"utf8")
const doc=JSON.parse(text),a=doc.asset,n=a.id,k=n==='used-microwave-oven'?200:500,r=a.representations[k]
if(process.env.WRITE==="yes")for(const [v,list] of Object.entries(r.geometry)){
 const pick=id=>list.find(x=>x.id===id)
 if(n==='used-dry-rotor-inline-pump'){
  pick('terminal-box').penMm=.16
  if(v==='elevation')for(const id of ['motor','flanges'])pick(id).penMm=.23
 }
 if(n==='used-forced-draught-oil-burner')for(const id of ['control-box','blast-tube'])pick(id).penMm=.2
 if(n==='used-microwave-oven')pick('glass').penMm=.2
 if(n==='circulation-pump'&&v==='elevation'&&!pick('flange')){
 const shape={...r.geometry.plan.find(x=>x.id==='flange'),z:1.35,points:[[.146,.032],[.142,.04],[.072,.042],[.064,.038],[.062,-.032],[.066,-.04],[.136,-.042],[.144,-.038]]}
 list.splice(2,0,shape)
 }
 if(n==='shower-head'&&v==='plan'){
 for(const [id,points] of [['hose',[[.088,-.014],[.085,-.019],[.081,-.025],[.045,-.1],[.035,-.1],[.073,-.02],[.079,-.014]]],['hose-rise',[[.101,0],[.091,-.022],[.08,-.022],[.084,0]]]]){
 const q=pick(id)
 delete q.d
 Object.assign(q,{kind:'poly',filled:true,points,closed:true,penMm:.2})
 }
 const rail=pick('rail')
 for(const field of ['x','y','w','h'])delete rail[field]
 const bend=(x,y,b,c)=>({at:[x,y,0],rx:.011,ry:.011,rotation:[b,c,b,-c]})
 Object.assign(rail,{kind:'loft',sections:[bend(.102,0,-.5,.5),bend(.102,-.042,-.56731,.42209),bend(.12,-.06,-.70704,.00952),bend(.77,-.06,.70704,.00952),bend(.788,-.042,.56731,.42209),bend(.788,0,.5,.5)]})
 pick('elbow').points=[[0,-.07],[.018,-.07],[.06,-.081],[.06,-.119],[.018,-.13],[0,-.13]]
 pick('holder').points=[[.043,-.02],[.12,-.02],[.12,.02],[.043,.02]]
 pick('head').points=[[-.016,.055],[.014,.055],[.014,-.055],[-.016,-.055]]
 }
}
const {violations}=measureSuitability(a,r,k,DEFAULT_PRINT_PROFILE)
const {views}=measureAsset(a,k)
const ious=['elevation','front','plan'].map(v=>views[v].iou)
console.log(n,ious,violations.slice(0,4))
if(!violations.length&&Math.min(...ious)>=.95){
 const issues=findingsOfText(JSON.stringify(doc))
 console.log(n,issues.length,issues.slice(0,3).map(i=>i.message.en))
 if(process.env.WRITE==='yes'&&issues.length===0){
 const matches=[...text.matchAll(new RegExp('"'+k+'"\\s*:\\s*(?=\\{)','g'))]
 for(const m of matches){
 const start=m.index+m[0].length
 let end=start,depth=0,quote=false
 do{const c=text[end++];if(quote&&c==='\\'){end++;continue}if(c==='"')quote=!quote;if(!quote)depth+=c==='{'?1:c==='}'?-1:0}while(depth)
 if(!JSON.parse(text.slice(start,end)).geometry)continue
 const next=text.slice(0,start)+JSON.stringify(r,null,2).replaceAll('\n','\n      ')+text.slice(end)
 if(JSON.stringify(JSON.parse(next))!==JSON.stringify(doc)||text!==readFileSync(path,"utf8")){const a=JSON.stringify(JSON.parse(next)),b=JSON.stringify(doc),i=[...a].findIndex((c,j)=>c!==b[j]);console.log(i,a.slice(i-40,i+60),b.slice(i-40,i+60));throw Error(path)}
 await Bun.write(path,next)
 break
 }
 }
}
}
