const nm=join(wt,"node_modules");let t=null;try{t=lstatSync(nm).isSymbolicLink()?sh("readlink",[nm]).trim():"dir";}catch{t="none";}
const l=join(home,".local","share","semio","launcher","bin");let ls=sh("ls",["-l",l]).split("\n").slice(1).map(x=>x.split(/\s+/).slice(4,9).join(" "));
return {nm:t.replace(home+"/","~/").slice(-120),l:ls.slice(0,4),tgt:(()=>{try{return existsSync(realpathSync(nm))}catch{return false}})()};
