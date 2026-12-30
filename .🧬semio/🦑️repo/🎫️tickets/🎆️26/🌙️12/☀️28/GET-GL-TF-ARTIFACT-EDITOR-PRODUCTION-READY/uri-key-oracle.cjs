const fs=require('node:fs');
const path=require('node:path').posix;
const uriParser=require('fast-uri');
const cases=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
for(const c of cases){
 const raw=c.uri.split(/[?#]/,1)[0];
 let got;
 if(!raw||/^data:/i.test(raw)||raw.includes('://')) got={unresolved:true};
 else {
  const parsed=uriParser.parse(c.uri);
  const parsedPath=(!parsed.error && !parsed.scheme && !parsed.host)?parsed.path:raw;
  let decoded;try{decoded=decodeURIComponent(parsedPath)}catch{decoded=raw}
  if(/^[\\/]/.test(decoded)||decoded.includes(':')||decoded.includes('\0')) got={unsafe:true};
  else {
   const resolved=path.resolve('/__package__',c.base,decoded.replaceAll('\\','/'));
   got=resolved==='/__package__'?{key:''}:resolved.startsWith('/__package__/')?{key:resolved.slice('/__package__/'.length)}:{unsafe:true};
  }
 }
 const expected=c.key!==undefined?{key:c.key}:c.unsafe?{unsafe:true}:{unresolved:true};
 if(JSON.stringify(got)!==JSON.stringify(expected)) throw new Error(JSON.stringify({c,got,expected}));
}
console.log(`fast-uri, Node decoding and path oracle: ${cases.length} cases passed`);
