const b=join(wt,".cache","b"),rows=[];
for(const n of readdirSync(b)){const d=join(b,n);let s;try{s=statSync(d);}catch{continue;}if(!s.isDirectory())continue;let m=null;try{m=statSync(join(d,"m"));}catch{}rows.push(n.replace("birth-","B").slice(0,5)+(existsSync(join(d,"fixed.dmg"))?"D":"")+(m?(m.dev!==s.dev?"M":"m"):"-"));}
return rows.join(",");
