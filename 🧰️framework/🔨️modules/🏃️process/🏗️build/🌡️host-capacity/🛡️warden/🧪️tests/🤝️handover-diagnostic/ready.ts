const argv=process.argv.slice(2),parent=JSON.parse(argv[argv.indexOf("--handover")+1]!).parent;
process.send?.({kind:"warden-ready-v1",pid:process.pid,parent,start:"fixture-start",code:"0123456789abcdef"});
setTimeout(()=>{},10000);
