import {readFile} from 'node:fs/promises';
export const row=JSON.parse(await readFile(import.meta.dir+'/wood-dovetail-router-socket.json','utf8'));
export const settings={...row.published,grainAngle:row.grainAngle,...Object.fromEntries(Object.entries(row.assumed).filter(([k])=>!['depth','bodyBottom'].includes(k)))};
export const tool=Object.keys(settings),arrays={bodySize:3,datum:3,bedMin:3,bedMax:3,fenceMin:3,fenceMax:3,clampMin:3,clampMax:3,railAMin:3,railAMax:3,railBMin:3,railBMax:3};
export const booleans=new Set(['clamped','jigRegistered','exitRetraced']);export const authored=['datum','routeLength','entryOffset','liftOffset','bodyBottom',...['bed','fence','clamp','railA','railB'].flatMap(k=>[k+'Min',k+'Max']),...booleans];
export const signed=new Set(['grainAngle','channelStart','channelEnd','entryOffset','liftOffset','bodyBottom',...authored.filter(k=>arrays[k])]),fields=[...tool,...authored];
export const snake=s=>s.replace(/[A-Z]/g,c=>'_'+c.toLowerCase()),paramUnit=k=>['grainAngle','angle'].includes(k)?'Angle':'Length',paramId=k=>k,term=(k,i)=>k+['X','Y','Z'][i];
export const measure={measure:'dovetailRouterSocket',...settings,datum:row.datum,routeLength:row.routeLength,entryOffset:row.entryOffset,liftOffset:row.liftOffset,bodyBottom:row.assumed.bodyBottom,...Object.fromEntries(['bed','fence','clamp','railA','railB'].flatMap(k=>[[k+'Min',row.fixture[k][0]],[k+'Max',row.fixture[k][1]]])),clamped:row.fixture.clamped,jigRegistered:row.fixture.jigRegistered,exitRetraced:row.fixture.exitRetraced};
export const recipe={recipe:'dovetailRouterSocket',...Object.fromEntries(tool.map(k=>[k,arrays[k]?Array.from({length:arrays[k]},(_,i)=>term(k,i)):k]))};
