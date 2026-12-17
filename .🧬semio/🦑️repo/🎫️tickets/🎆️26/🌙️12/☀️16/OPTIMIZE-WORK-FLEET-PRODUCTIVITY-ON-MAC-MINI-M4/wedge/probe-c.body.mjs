const ps=sh("ps",["-axo","pid=,ppid=,etime=,comm="]).split("\n").filter(x=>/boot\.|bun|repo|sh$/.test(x)&&!/probe|ps /.test(x)).map(x=>x.trim().replace(/\/Users\/ueli\//,"~/").slice(-48));
const lc=sh("launchctl",["print","gui/"+process.getuid()+"/"+(readdirSync(join(home,"Library","LaunchAgents")).find(f=>/replica|boot/.test(f))||"x").replace(".plist","")]).match(/pid = \d+|state = \w+|last exit code = \S+/g);
return {ps:ps.slice(0,6),lc};
